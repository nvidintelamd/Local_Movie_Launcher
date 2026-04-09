use crate::config;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Movie {
    pub title: String,
    pub video_path: String,
    pub folder: String,
    pub poster_path: Option<String>,
    pub poster_missing: bool,
}

fn movies_path() -> Result<PathBuf, String> {
    Ok(config::project_root()?.join("data").join("movies.json"))
}

pub fn load_movies() -> Result<Vec<Movie>, String> {
    let path = movies_path()?;
    if !path.exists() {
        save_movies(&[])?;
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(path).map_err(|e| format!("Failed to read movies.json: {e}"))?;
    serde_json::from_str::<Vec<Movie>>(&raw).map_err(|e| format!("Invalid movies.json: {e}"))
}

pub fn save_movies(movies: &[Movie]) -> Result<(), String> {
    let path = movies_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create data directory: {e}"))?;
    }
    let json = serde_json::to_string_pretty(movies).map_err(|e| format!("Failed to encode movies: {e}"))?;
    fs::write(path, json).map_err(|e| format!("Failed to write movies.json: {e}"))
}
