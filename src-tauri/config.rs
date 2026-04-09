use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub movie_directory: Option<String>,
    pub potplayer_path: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            movie_directory: None,
            potplayer_path: String::from("C:\\Program Files\\DAUM\\PotPlayer\\PotPlayerMini64.exe"),
        }
    }
}

pub fn project_root() -> Result<PathBuf, String> {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .map(|p| p.to_path_buf())
        .ok_or_else(|| String::from("Failed to resolve project root"))
}

pub fn config_path() -> Result<PathBuf, String> {
    Ok(project_root()?.join("config.json"))
}

pub fn load_config() -> Result<AppConfig, String> {
    let path = config_path()?;
    if !path.exists() {
        let cfg = AppConfig::default();
        save_config(&cfg)?;
        return Ok(cfg);
    }

    let raw = fs::read_to_string(&path).map_err(|e| format!("Failed to read config.json: {e}"))?;
    serde_json::from_str::<AppConfig>(&raw).map_err(|e| format!("Invalid config.json: {e}"))
}

pub fn save_config(cfg: &AppConfig) -> Result<(), String> {
    let path = config_path()?;
    let json = serde_json::to_string_pretty(cfg).map_err(|e| format!("Failed to encode config: {e}"))?;
    fs::write(path, json).map_err(|e| format!("Failed to write config.json: {e}"))
}
