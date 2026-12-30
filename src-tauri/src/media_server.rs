use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::time::timeout;
use uuid::Uuid;

#[derive(Clone)]
pub struct MediaServerInfo {
    pub port: u16,
    pub token: String,
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Strictly allow only known media file extensions (prevents arbitrary file read via loopback).
pub fn allowed_media_mime(path: &Path) -> Option<&'static str> {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .as_deref()
    {
        Some("mp4") | Some("m4v") => Some("video/mp4"),
        Some("webm") => Some("video/webm"),
        Some("mkv") => Some("video/x-matroska"),
        Some("png") => Some("image/png"),
        Some("jpg") | Some("jpeg") => Some("image/jpeg"),
        Some("webp") => Some("image/webp"),
        Some("gif") => Some("image/gif"),
        Some("mp3") => Some("audio/mpeg"),
        Some("ogg") | Some("opus") => Some("audio/ogg"),
        Some("flac") => Some("audio/flac"),
        Some("wav") => Some("audio/wav"),
        Some("m4a") => Some("audio/mp4"),
        _ => None,
    }
}

pub fn start_media_server() -> Result<MediaServerInfo, String> {
    let std_listener = std::net::TcpListener::bind("127.0.0.1:0")
        .map_err(|e| format!("Failed to bind local media server: {e}"))?;
    std_listener
        .set_nonblocking(true)
        .map_err(|e| format!("Failed to set nonblocking: {e}"))?;
    let port = std_listener
        .local_addr()
        .map_err(|e| format!("Failed to read media server port: {e}"))?
        .port();
    let token = Uuid::new_v4().to_string();
    let expected_token = Arc::new(token.clone());

    std::thread::spawn(move || {
        let rt = match tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            Ok(r) => r,
            Err(_) => return,
        };

        rt.block_on(async move {
            let listener = match TcpListener::from_std(std_listener) {
                Ok(l) => l,
                Err(_) => return,
            };

            loop {
                let Ok((mut socket, _)) = listener.accept().await else {
                    continue;
                };
                let tok = expected_token.clone();
                tokio::spawn(async move {
                    let mut req_buf = vec![0u8; 8192];
                    let n = match timeout(Duration::from_secs(5), socket.read(&mut req_buf)).await {
                        Ok(Ok(n)) if n > 0 => n,
                        _ => return,
                    };
                    let req_str = String::from_utf8_lossy(&req_buf[..n]);
                    let mut lines = req_str.lines();
                    let request_line = lines.next().unwrap_or("");
                    let mut parts = request_line.split_whitespace();
                    let method = parts.next().unwrap_or("");
                    let target = parts.next().unwrap_or("");

                    if method != "GET" && method != "HEAD" {
                        let _ = socket
                            .write_all(b"HTTP/1.1 405 Method Not Allowed\r\nContent-Length: 0\r\n\r\n")
                            .await;
                        return;
                    }

                    let (route, query) = target.split_once('?').unwrap_or((target, ""));
                    if route != "/media" {
                        let _ = socket
                            .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n")
                            .await;
                        return;
                    }

                    let mut req_token = None;
                    let mut req_path = None;
                    for pair in query.split('&') {
                        if let Some((k, v)) = pair.split_once('=') {
                            match k {
                                "token" => req_token = Some(percent_decode(v)),
                                "path" => req_path = Some(percent_decode(v)),
                                _ => {}
                            }
                        }
                    }

                    let valid_token = req_token
                        .as_deref()
                        .map(|t| constant_time_eq(t.as_bytes(), tok.as_bytes()))
                        .unwrap_or(false);

                    if !valid_token {
                        let _ = socket
                            .write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n")
                            .await;
                        return;
                    }

                    let Some(file_path_str) = req_path else {
                        let _ = socket
                            .write_all(b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\n\r\n")
                            .await;
                        return;
                    };

                    // Reject null bytes and canonicalize path to resolve symlinks cleanly
                    if file_path_str.contains('\0') {
                        let _ = socket
                            .write_all(b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\n\r\n")
                            .await;
                        return;
                    }

                    let Ok(canonical) = std::fs::canonicalize(Path::new(&file_path_str)) else {
                        let _ = socket
                            .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n")
                            .await;
                        return;
                    };

                    // Enforce strict media extension allowlist AFTER symlink resolution
                    let Some(mime) = allowed_media_mime(&canonical) else {
                        let _ = socket
                            .write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n")
                            .await;
                        return;
                    };

                    let mut file = match File::open(&canonical) {
                        Ok(f) => f,
                        Err(_) => {
                            let _ = socket
                                .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n")
                                .await;
                            return;
                        }
                    };

                    let total_len = match file.metadata() {
                        Ok(m) if m.is_file() => m.len(),
                        _ => {
                            let _ = socket
                                .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n")
                                .await;
                            return;
                        }
                    };

                    let mut range_header: Option<&str> = None;
                    for line in lines {
                        if let Some((k, v)) = line.split_once(':') {
                            if k.eq_ignore_ascii_case("range") {
                                range_header = Some(v.trim());
                                break;
                            }
                        }
                    }

                    let (status_line, start, end) = if let Some(rh) = range_header {
                        if let Some(spec) = rh.strip_prefix("bytes=") {
                            let first_range = spec.split(',').next().unwrap_or("");
                            let (s_str, e_str) = first_range.split_once('-').unwrap_or(("", ""));
                            let start = s_str.parse::<u64>().unwrap_or(0);
                            let end = if e_str.is_empty() {
                                total_len.saturating_sub(1)
                            } else {
                                e_str
                                    .parse::<u64>()
                                    .unwrap_or(total_len.saturating_sub(1))
                                    .min(total_len.saturating_sub(1))
                            };
                            if start <= end && start < total_len {
                                ("HTTP/1.1 206 Partial Content", start, end)
                            } else {
                                let _ = socket
                                    .write_all(
                                        format!(
                                            "HTTP/1.1 416 Range Not Satisfiable\r\nContent-Range: bytes */{total_len}\r\nContent-Length: 0\r\n\r\n"
                                        )
                                        .as_bytes(),
                                    )
                                    .await;
                                return;
                            }
                        } else {
                            ("HTTP/1.1 200 OK", 0, total_len.saturating_sub(1))
                        }
                    } else {
                        ("HTTP/1.1 200 OK", 0, total_len.saturating_sub(1))
                    };

                    let content_len = if total_len == 0 { 0 } else { end - start + 1 };
                    let mut headers = format!(
                        "{status_line}\r\nContent-Type: {mime}\r\nX-Content-Type-Options: nosniff\r\nAccept-Ranges: bytes\r\nCache-Control: private, max-age=3600\r\nContent-Length: {content_len}\r\nConnection: close\r\n"
                    );
                    if status_line.contains("206") {
                        headers.push_str(&format!("Content-Range: bytes {start}-{end}/{total_len}\r\n"));
                    }
                    headers.push_str("\r\n");

                    if socket.write_all(headers.as_bytes()).await.is_err() {
                        return;
                    }
                    if method == "HEAD" || content_len == 0 {
                        return;
                    }

                    if file.seek(SeekFrom::Start(start)).is_err() {
                        return;
                    }

                    let mut remaining = content_len;
                    let mut chunk = vec![0u8; 256 * 1024];
                    while remaining > 0 {
                        let to_read = (remaining as usize).min(chunk.len());
                        match file.read(&mut chunk[..to_read]) {
                            Ok(0) => break,
                            Ok(read_n) => {
                                if socket.write_all(&chunk[..read_n]).await.is_err() {
                                    break;
                                }
                                remaining -= read_n as u64;
                            }
                            Err(_) => break,
                        }
                    }
                });
            }
        });
    });

    Ok(MediaServerInfo { port, token })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::net::TcpStream;

    fn send_raw_http(port: u16, req: &str) -> String {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        stream.write_all(req.as_bytes()).unwrap();
        let mut resp = String::new();
        let _ = stream.read_to_string(&mut resp);
        resp
    }

    #[test]
    fn media_server_enforces_token_allowlist_and_ranges() {
        let info = start_media_server().unwrap();
        std::thread::sleep(Duration::from_millis(80));

        let tmp_mp4 = std::env::temp_dir().join("studyspace_test_loop.mp4");
        let tmp_txt = std::env::temp_dir().join("studyspace_test_secret.txt");
        std::fs::write(&tmp_mp4, b"0123456789abcdefghij").unwrap();
        std::fs::write(&tmp_txt, b"SECRET_DATA").unwrap();

        // 1. Wrong token -> 403
        let r1 = send_raw_http(
            info.port,
            &format!(
                "GET /media?token=wrong&path={} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n",
                tmp_mp4.to_string_lossy()
            ),
        );
        assert!(r1.starts_with("HTTP/1.1 403"), "Expected 403, got: {r1}");

        // 2. Valid token but non-media .txt -> 403 (arbitrary file read blocked!)
        let r2 = send_raw_http(
            info.port,
            &format!(
                "GET /media?token={}&path={} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n",
                info.token,
                tmp_txt.to_string_lossy()
            ),
        );
        assert!(r2.starts_with("HTTP/1.1 403"), "Expected 403 for .txt, got: {r2}");
        assert!(!r2.contains("SECRET_DATA"));

        // 3. Valid token + valid .mp4 + Range request -> 206 Partial Content
        let r3 = send_raw_http(
            info.port,
            &format!(
                "GET /media?token={}&path={} HTTP/1.1\r\nHost: 127.0.0.1\r\nRange: bytes=0-9\r\n\r\n",
                info.token,
                tmp_mp4.to_string_lossy()
            ),
        );
        assert!(r3.starts_with("HTTP/1.1 206"), "Expected 206, got: {r3}");
        assert!(r3.contains("Content-Range: bytes 0-9/20"));
        assert!(r3.contains("X-Content-Type-Options: nosniff"));
        assert!(r3.ends_with("0123456789"));

        // 4. POST method -> 405
        let r4 = send_raw_http(info.port, "POST /media HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
        assert!(r4.starts_with("HTTP/1.1 405"), "Expected 405, got: {r4}");

        let _ = std::fs::remove_file(&tmp_mp4);
        let _ = std::fs::remove_file(&tmp_txt);
    }
}
