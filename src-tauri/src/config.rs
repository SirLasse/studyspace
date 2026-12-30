use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaItem {
    pub id: String,
    pub name: String,
    pub path: String,
    pub kind: String, // "image" | "video" | "audio"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetPos {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetSize {
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub pomodoro_minutes: u32,
    pub short_break_minutes: u32,
    pub long_break_minutes: u32,
    pub long_break_interval: u32,
    pub countdown_minutes: u32,
    pub auto_start_breaks: bool,
    pub auto_start_focus: bool,
    pub daily_goal_minutes: u32,
    pub notifications_enabled: bool,
    pub chime_enabled: bool,
    pub chime_volume: f32,
    pub active_scene: String,
    pub background_dim: f32,
    pub background_blur: f32,
    pub lite_mode: bool,
    pub master_volume: f32,
    pub builtin_sound_volumes: HashMap<String, f32>,
    pub custom_backgrounds: Vec<MediaItem>,
    pub custom_audio_tracks: Vec<MediaItem>,
    pub preferred_mpris_player: Option<String>,
    pub widget_visibility: HashMap<String, bool>,
    pub widget_positions: HashMap<String, WidgetPos>,
    pub widget_sizes: HashMap<String, WidgetSize>,
}

impl Default for AppConfig {
    fn default() -> Self {
        let mut vis = HashMap::new();
        vis.insert("timer".into(), true);
        vis.insert("goals".into(), true);
        vis.insert("audio".into(), false);
        vis.insert("spotify".into(), true);
        vis.insert("scenes".into(), false);
        vis.insert("quotes".into(), true);
        vis.insert("breathing".into(), false);
        vis.insert("notes".into(), false);

        Self {
            pomodoro_minutes: 25,
            short_break_minutes: 5,
            long_break_minutes: 15,
            long_break_interval: 4,
            countdown_minutes: 45,
            auto_start_breaks: false,
            auto_start_focus: false,
            daily_goal_minutes: 120,
            notifications_enabled: true,
            chime_enabled: true,
            chime_volume: 0.7,
            active_scene: "lofi-night".into(),
            background_dim: 0.28,
            background_blur: 0.0,
            lite_mode: false,
            master_volume: 0.85,
            builtin_sound_volumes: HashMap::new(),
            custom_backgrounds: Vec::new(),
            custom_audio_tracks: Vec::new(),
            preferred_mpris_player: None,
            widget_visibility: vis,
            widget_positions: HashMap::new(),
            widget_sizes: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppPaths {
    pub config_path: String,
    pub db_path: String,
}

pub fn config_file_path() -> Result<PathBuf, String> {
    let base = dirs::config_dir().ok_or("Could not resolve XDG config directory")?;
    let dir = base.join("studyspace");
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create config dir: {e}"))?;
    Ok(dir.join("config.json"))
}

pub fn data_db_path() -> Result<PathBuf, String> {
    let base = dirs::data_local_dir().ok_or("Could not resolve XDG data directory")?;
    let dir = base.join("studyspace");
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create data dir: {e}"))?;
    Ok(dir.join("studyspace.db"))
}

pub fn load_config() -> Result<AppConfig, String> {
    let path = config_file_path()?;
    if !path.exists() {
        let cfg = AppConfig::default();
        save_config(&cfg)?;
        return Ok(cfg);
    }
    let raw = fs::read_to_string(&path).map_err(|e| format!("Failed to read config: {e}"))?;
    let cfg: AppConfig = serde_json::from_str(&raw).unwrap_or_default();
    Ok(cfg)
}

pub fn save_config(cfg: &AppConfig) -> Result<(), String> {
    let path = config_file_path()?;
    let json = serde_json::to_string_pretty(cfg).map_err(|e| format!("Serialize error: {e}"))?;
    fs::write(&path, json).map_err(|e| format!("Failed to write config: {e}"))?;
    Ok(())
}
