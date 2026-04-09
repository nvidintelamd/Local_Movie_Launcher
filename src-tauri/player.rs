use crate::config;
use std::process::Command;

pub fn play_video(video_path: &str) -> Result<(), String> {
    let cfg = config::load_config()?;
    let potplayer = cfg.potplayer_path.trim();
    if potplayer.is_empty() {
        return Err(String::from("PotPlayer path is empty in config.json"));
    }

    Command::new(potplayer)
        .arg(video_path)
        .spawn()
        .map_err(|e| format!("Failed to launch PotPlayer: {e}"))?;

    Ok(())
}
