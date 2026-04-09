#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod db;
mod organizer;
mod player;
mod scanner;
mod logger;

use serde::Serialize;
use std::{
    collections::HashMap,
    panic,
    path::{Component, Path, Prefix},
    process::Command,
};

#[derive(Debug, Serialize)]
struct MoviesResponse {
    movies: Vec<db::Movie>,
    movie_directory: Option<String>,
    potplayer_path: String,
}

#[derive(Debug, Serialize)]
struct NtfsCheckResult {
    drive_letter: Option<String>,
    is_ntfs: bool,
    file_system: Option<String>,
    warning: Option<String>,
}

#[tauri::command]
fn get_movies() -> Result<MoviesResponse, String> {
    let cfg = config::load_config()?;
    let movies = db::load_movies()?;
    Ok(MoviesResponse {
        movies,
        movie_directory: cfg.movie_directory,
        potplayer_path: cfg.potplayer_path,
    })
}

#[tauri::command]
fn select_folder() -> Result<Option<String>, String> {
    let script = "Add-Type -AssemblyName System.Windows.Forms; \
                  $dialog = New-Object System.Windows.Forms.FolderBrowserDialog; \
                  $dialog.ShowNewFolderButton = $true; \
                  if ($dialog.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) { \
                    Write-Output $dialog.SelectedPath \
                  }";

    let output = std::process::Command::new("powershell")
        .arg("-NoProfile")
        .arg("-Command")
        .arg(script)
        .output()
        .map_err(|e| format!("Failed to open folder picker: {e}"))?;

    if !output.status.success() {
        return Err(String::from("Folder picker failed"));
    }

    let selected = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let path = if selected.is_empty() { None } else { Some(selected) };

    if let Some(ref movie_dir) = path {
        let mut cfg = config::load_config()?;
        cfg.movie_directory = Some(movie_dir.clone());
        config::save_config(&cfg)?;
    }

    Ok(path)
}

#[tauri::command]
fn scan_library(movie_directory: String) -> Result<Vec<db::Movie>, String> {
    logger::log_line(&format!("scan_library start folder={}", movie_directory));

    let movie_dir = movie_directory.trim();
    if movie_dir.is_empty() {
        logger::log_line("scan_library aborted: empty folder");
        return Err(String::from("Movie directory cannot be empty"));
    }

    let root = Path::new(movie_dir);
    if !root.exists() {
        logger::log_line("scan_library aborted: folder does not exist");
        return Err(format!("Movie directory does not exist: {movie_dir}"));
    }
    if !root.is_dir() {
        logger::log_line("scan_library aborted: path is not directory");
        return Err(format!("Path is not a folder: {movie_dir}"));
    }

    let mut cfg = config::load_config()?;
    cfg.movie_directory = Some(movie_dir.to_string());
    config::save_config(&cfg)?;

    let found_paths = match scanner::scan_video_paths(root) {
        Ok(v) => v,
        Err(e) => {
            logger::log_line(&format!("scan_library es failed: {}", e));
            return Err(e);
        }
    };
    logger::log_line(&format!("scan_library es returned {} items", found_paths.len()));
    let mut dedup: HashMap<String, db::Movie> = HashMap::new();
    let mut skipped = 0usize;

    for video_path in found_paths {
        let step = panic::catch_unwind(|| -> Result<Option<db::Movie>, String> {
            if !video_path.exists() {
                return Ok(None);
            }

            let (normalized_video, folder, title) = organizer::ensure_movie_folder(&video_path, root)?;
            let poster = organizer::find_poster(&folder, &normalized_video);
            let poster_path = poster.map(|p| p.to_string_lossy().to_string());

            Ok(Some(db::Movie {
                title,
                video_path: normalized_video.to_string_lossy().to_string(),
                folder: folder.to_string_lossy().to_string(),
                poster_missing: poster_path.is_none(),
                poster_path,
            }))
        });

        match step {
            Ok(Ok(Some(movie))) => {
                dedup.insert(movie.video_path.to_lowercase(), movie);
            }
            Ok(Ok(None)) => {
                skipped += 1;
            }
            Ok(Err(e)) => {
                skipped += 1;
                logger::log_line(&format!("scan_library item skipped path={} err={}", video_path.display(), e));
            }
            Err(_) => {
                skipped += 1;
                logger::log_line(&format!("scan_library panic on path={}", video_path.display()));
            }
        }
    }

    let mut movies: Vec<db::Movie> = dedup.into_values().collect();
    movies.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    if let Err(e) = db::save_movies(&movies) {
        logger::log_line(&format!("scan_library save_movies failed: {}", e));
        return Err(e);
    }
    logger::log_line(&format!(
        "scan_library done saved={} skipped={}",
        movies.len(),
        skipped
    ));
    Ok(movies)
}

#[tauri::command]
fn play_movie(video_path: String) -> Result<(), String> {
    player::play_video(&video_path)
}

#[tauri::command]
fn open_folder(folder: String) -> Result<(), String> {
    if folder.trim().is_empty() {
        return Err(String::from("Folder path is empty"));
    }
    Command::new("explorer.exe")
        .arg(&folder)
        .spawn()
        .map_err(|e| format!("Failed to open folder: {e}"))?;
    Ok(())
}

#[tauri::command]
fn open_external(url: String) -> Result<(), String> {
    if url.trim().is_empty() {
        return Err(String::from("URL is empty"));
    }

    Command::new("cmd")
        .arg("/C")
        .arg("start")
        .arg("")
        .arg(&url)
        .spawn()
        .map_err(|e| format!("Failed to open url: {e}"))?;
    Ok(())
}

#[tauri::command]
fn open_library_folder() -> Result<(), String> {
    let cfg = config::load_config()?;
    let folder = cfg
        .movie_directory
        .ok_or_else(|| String::from("Library folder is not set"))?;
    open_folder(folder)
}

#[tauri::command]
fn append_client_log(message: String) -> Result<(), String> {
    logger::log_line(&format!("client {}", message));
    Ok(())
}

#[tauri::command]
fn check_disk_ntfs(folder: String) -> Result<NtfsCheckResult, String> {
    if folder.trim().is_empty() {
        return Ok(NtfsCheckResult {
            drive_letter: None,
            is_ntfs: true,
            file_system: None,
            warning: None,
        });
    }

    let drive = extract_drive_letter(&folder);
    let Some(drive_letter) = drive else {
        return Ok(NtfsCheckResult {
            drive_letter: None,
            is_ntfs: true,
            file_system: None,
            warning: None,
        });
    };

    let volume = format!("{drive_letter}:");
    let output = Command::new("cmd")
        .arg("/C")
        .arg("fsutil")
        .arg("fsinfo")
        .arg("volumeinfo")
        .arg(&volume)
        .output()
        .map_err(|e| format!("Failed to check file system type: {e}"))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let file_system = parse_file_system_name(&stdout);
    let is_ntfs = file_system
        .as_ref()
        .map(|v| v.to_uppercase().contains("NTFS"))
        .unwrap_or(false);

    let warning = if is_ntfs {
        None
    } else {
        Some(format!(
            "该磁盘地址不是NTFS，\nEverything不能对非NTFS磁盘做实时更新\n你需要进入GUI的Everything，点击工具 → 选项 → 文件夹 → 选中{}  → 点 重扫描手动来手动更新影视库.",
            folder
        ))
    };

    Ok(NtfsCheckResult {
        drive_letter: Some(drive_letter),
        is_ntfs,
        file_system,
        warning,
    })
}

fn extract_drive_letter(path: &str) -> Option<String> {
    let candidate = Path::new(path);
    let first = candidate.components().next()?;
    match first {
        Component::Prefix(prefix_component) => match prefix_component.kind() {
            Prefix::Disk(letter) | Prefix::VerbatimDisk(letter) => Some((letter as char).to_string()),
            _ => None,
        },
        _ => None,
    }
}

fn parse_file_system_name(stdout: &str) -> Option<String> {
    for line in stdout.lines() {
        let lower = line.to_lowercase();
        if lower.contains("file system name") || line.contains("文件系统名称") {
            let value = line
                .split(':')
                .nth(1)
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty());
            if value.is_some() {
                return value;
            }
        }
    }

    if stdout.to_uppercase().contains("NTFS") {
        return Some(String::from("NTFS"));
    }
    None
}

fn main() {
    panic::set_hook(Box::new(|info| {
        logger::log_line(&format!("panic: {}", info));
    }));

    let app = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            scan_library,
            get_movies,
            play_movie,
            select_folder,
            open_folder,
            open_external,
            open_library_folder,
            check_disk_ntfs,
            append_client_log
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    logger::log_line("runtime app built");
    app.run(|_app_handle, event| {
        use tauri::RunEvent;
        match event {
            RunEvent::Ready => logger::log_line("runtime event: ready"),
            RunEvent::Resumed => logger::log_line("runtime event: resumed"),
            RunEvent::Exit => logger::log_line("runtime event: exit"),
            RunEvent::ExitRequested { .. } => logger::log_line("runtime event: exit_requested"),
            RunEvent::WindowEvent { label, event, .. } => {
                logger::log_line(&format!("runtime window_event: {} {:?}", label, event));
            }
            _ => {}
        }
    });
}
