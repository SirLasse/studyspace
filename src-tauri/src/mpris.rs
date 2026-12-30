use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use zbus::zvariant::OwnedValue;
use zbus::{Connection, Proxy};

fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { TABLE[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[(n & 63) as usize] as char } else { '=' });
    }
    out
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex_str) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex_str, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn resolve_art_url(raw: String) -> Option<String> {
    if raw.is_empty() {
        return None;
    }
    // Fix legacy Spotify Desktop MPRIS URL
    if let Some(rest) = raw.strip_prefix("https://open.spotify.com/image/") {
        if rest.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
            return Some(format!("https://i.scdn.co/image/{rest}"));
        }
        return None;
    }
    // Convert local file:// artUrl (e.g., Firefox/Chromium MPRIS cache) into an inline data URI
    // Strictly validate image magic bytes before encoding
    if let Some(path_part) = raw.strip_prefix("file://") {
        let decoded = percent_decode(path_part);
        if let Ok(bytes) = fs::read(&decoded) {
            if bytes.len() <= 4 * 1024 * 1024 {
                let mime = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
                    Some("image/png")
                } else if bytes.starts_with(b"\xFF\xD8\xFF") {
                    Some("image/jpeg")
                } else if bytes.starts_with(b"RIFF") && bytes.len() > 12 && &bytes[8..12] == b"WEBP" {
                    Some("image/webp")
                } else {
                    None
                };
                if let Some(m) = mime {
                    return Some(format!("data:{m};base64,{}", base64_encode(&bytes)));
                }
            }
        }
        return None;
    }
    // Only allow safe HTTPS album art URLs (blocks javascript:, data:, file: spoofing)
    if raw.starts_with("https://") {
        return Some(raw);
    }
    None
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MprisPlayerInfo {
    pub bus_name: String,
    pub display_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MprisState {
    pub available: bool,
    pub players: Vec<MprisPlayerInfo>,
    pub active_bus_name: Option<String>,
    pub player_name: Option<String>,
    pub playback_status: String, // "Playing" | "Paused" | "Stopped"
    pub title: String,
    pub artist: String,
    pub album: String,
    pub art_url: Option<String>,
    pub length_us: i64,
    pub position_us: i64,
    pub can_go_next: bool,
    pub can_go_previous: bool,
}

impl Default for MprisState {
    fn default() -> Self {
        Self {
            available: false,
            players: Vec::new(),
            active_bus_name: None,
            player_name: None,
            playback_status: "Stopped".into(),
            title: String::new(),
            artist: String::new(),
            album: String::new(),
            art_url: None,
            length_us: 0,
            position_us: 0,
            can_go_next: false,
            can_go_previous: false,
        }
    }
}

fn pretty_player_name(bus_name: &str) -> String {
    let raw = bus_name
        .strip_prefix("org.mpris.MediaPlayer2.")
        .unwrap_or(bus_name);
    let base = raw.split('.').next().unwrap_or(raw);
    let mut chars = base.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => base.to_string(),
    }
}

fn value_as_string(val: &OwnedValue) -> Option<String> {
    String::try_from(val.clone()).ok()
}

fn value_as_string_vec(val: &OwnedValue) -> Option<Vec<String>> {
    Vec::<String>::try_from(val.clone()).ok()
}

fn value_as_i64(val: &OwnedValue) -> Option<i64> {
    if let Ok(v) = i64::try_from(val.clone()) {
        return Some(v);
    }
    if let Ok(v) = u64::try_from(val.clone()) {
        return Some(v as i64);
    }
    if let Ok(v) = i32::try_from(val.clone()) {
        return Some(v as i64);
    }
    None
}

pub async fn get_mpris_state(preferred: Option<String>) -> MprisState {
    let conn = match Connection::session().await {
        Ok(c) => c,
        Err(_) => return MprisState::default(),
    };

    let dbus_proxy = match Proxy::new(
        &conn,
        "org.freedesktop.DBus",
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
    )
    .await
    {
        Ok(p) => p,
        Err(_) => return MprisState::default(),
    };

    let names: Vec<String> = match dbus_proxy.call("ListNames", &()).await {
        Ok(n) => n,
        Err(_) => return MprisState::default(),
    };

    let mpris_names: Vec<String> = names
        .into_iter()
        .filter(|n| n.starts_with("org.mpris.MediaPlayer2."))
        .collect();

    if mpris_names.is_empty() {
        return MprisState::default();
    }

    let players: Vec<MprisPlayerInfo> = mpris_names
        .iter()
        .map(|b| MprisPlayerInfo {
            bus_name: b.clone(),
            display_name: pretty_player_name(b),
        })
        .collect();

    // Pick preferred player, else prioritize Spotify/spotifyd/ncspot, else first
    let chosen = preferred
        .as_ref()
        .and_then(|pref| mpris_names.iter().find(|n| *n == pref).cloned())
        .or_else(|| {
            mpris_names
                .iter()
                .find(|n| {
                    let lower = n.to_lowercase();
                    lower.contains("spotify") || lower.contains("ncspot")
                })
                .cloned()
        })
        .unwrap_or_else(|| mpris_names[0].clone());

    let player_proxy = match Proxy::new(
        &conn,
        chosen.as_str(),
        "/org/mpris/MediaPlayer2",
        "org.mpris.MediaPlayer2.Player",
    )
    .await
    {
        Ok(p) => p,
        Err(_) => {
            return MprisState {
                available: false,
                players,
                ..MprisState::default()
            };
        }
    };

    let playback_status: String = player_proxy
        .get_property("PlaybackStatus")
        .await
        .unwrap_or_else(|_| "Stopped".into());

    let position_us: i64 = player_proxy.get_property("Position").await.unwrap_or(0);
    let can_go_next: bool = player_proxy.get_property("CanGoNext").await.unwrap_or(true);
    let can_go_previous: bool = player_proxy
        .get_property("CanGoPrevious")
        .await
        .unwrap_or(true);

    let metadata: HashMap<String, OwnedValue> = player_proxy
        .get_property("Metadata")
        .await
        .unwrap_or_default();

    let title = metadata
        .get("xesam:title")
        .and_then(value_as_string)
        .unwrap_or_default();

    let artist = metadata
        .get("xesam:artist")
        .and_then(value_as_string_vec)
        .map(|v| v.join(", "))
        .or_else(|| metadata.get("xesam:artist").and_then(value_as_string))
        .unwrap_or_default();

    let album = metadata
        .get("xesam:album")
        .and_then(value_as_string)
        .unwrap_or_default();

    let art_url = metadata
        .get("mpris:artUrl")
        .and_then(value_as_string)
        .and_then(resolve_art_url);

    let length_us = metadata
        .get("mpris:length")
        .and_then(value_as_i64)
        .unwrap_or(0);

    MprisState {
        available: true,
        players,
        player_name: Some(pretty_player_name(&chosen)),
        active_bus_name: Some(chosen),
        playback_status,
        title,
        artist,
        album,
        art_url,
        length_us,
        position_us,
        can_go_next,
        can_go_previous,
    }
}

pub async fn send_mpris_action(bus_name: &str, action: &str) -> Result<(), String> {
    if !bus_name.starts_with("org.mpris.MediaPlayer2.") {
        return Err("Invalid MPRIS bus name".into());
    }
    let conn = Connection::session()
        .await
        .map_err(|e| format!("D-Bus error: {e}"))?;
    let proxy = Proxy::new(
        &conn,
        bus_name,
        "/org/mpris/MediaPlayer2",
        "org.mpris.MediaPlayer2.Player",
    )
    .await
    .map_err(|e| format!("MPRIS proxy error: {e}"))?;

    let method = match action {
        "play_pause" => "PlayPause",
        "play" => "Play",
        "pause" => "Pause",
        "next" => "Next",
        "previous" => "Previous",
        _ => return Err("Unknown MPRIS action".into()),
    };

    proxy
        .call_noreply(method, &())
        .await
        .map_err(|e| format!("MPRIS action {method} failed: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_art_url_security_and_rewrites() {
        // Legacy Spotify rewrite
        assert_eq!(
            resolve_art_url("https://open.spotify.com/image/ab67616d00001e02".into()),
            Some("https://i.scdn.co/image/ab67616d00001e02".into())
        );
        // Reject unsafe schemes
        assert_eq!(resolve_art_url("javascript:alert(1)".into()), None);
        assert_eq!(resolve_art_url("data:text/html,<script>x</script>".into()), None);
        assert_eq!(resolve_art_url("http://insecure.example/a.png".into()), None);
        // Valid HTTPS passes
        assert_eq!(
            resolve_art_url("https://i.scdn.co/image/abc".into()),
            Some("https://i.scdn.co/image/abc".into())
        );

        // Local PNG passes magic-byte check, non-image text file is rejected
        let tmp_png = std::env::temp_dir().join("studyspace_test_cover.png");
        let tmp_txt = std::env::temp_dir().join("studyspace_test_fake.png");
        let _ = fs::write(&tmp_png, b"\x89PNG\r\n\x1a\n0000");
        let _ = fs::write(&tmp_txt, b"root:x:0:0:root:/root:/bin/bash");

        let ok_res = resolve_art_url(format!("file://{}", tmp_png.to_string_lossy()));
        assert!(ok_res.as_deref().unwrap_or("").starts_with("data:image/png;base64,"));

        let bad_res = resolve_art_url(format!("file://{}", tmp_txt.to_string_lossy()));
        assert_eq!(bad_res, None);

        let _ = fs::remove_file(&tmp_png);
        let _ = fs::remove_file(&tmp_txt);
    }
}
