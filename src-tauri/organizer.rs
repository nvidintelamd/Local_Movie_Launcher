use std::{
    fs,
    path::{Path, PathBuf},
};

pub fn ensure_movie_folder(video_path: &Path, library_root: &Path) -> Result<(PathBuf, PathBuf, String), String> {
    let file_name = video_path
        .file_name()
        .ok_or_else(|| format!("Invalid file path: {}", video_path.display()))?;
    let file_stem = video_path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| String::from("Unknown Movie"));

    let parent = video_path
        .parent()
        .ok_or_else(|| format!("No parent folder for {}", video_path.display()))?;

    if normalize(parent) == normalize(library_root) {
        let title = sanitize_title(&file_stem);
        let target_dir = library_root.join(&title);
        fs::create_dir_all(&target_dir).map_err(|e| format!("Failed to create folder {}: {e}", target_dir.display()))?;
        let target_video = target_dir.join(file_name);

        if normalize(&target_video) != normalize(video_path) {
            if target_video.exists() {
                return Err(format!("Target file already exists: {}", target_video.display()));
            }
            fs::rename(video_path, &target_video).map_err(|e| {
                format!(
                    "Failed to move video from {} to {}: {e}",
                    video_path.display(),
                    target_video.display()
                )
            })?;
        }

        move_sidecar_poster_if_exists(parent, &target_dir, &file_stem)?;

        return Ok((target_video, target_dir, title));
    }

    let folder = parent.to_path_buf();
    let title = folder
        .file_name()
        .map(|v| v.to_string_lossy().to_string())
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| sanitize_title(&file_stem));

    Ok((video_path.to_path_buf(), folder, title))
}

pub fn find_poster(folder: &Path, video_path: &Path) -> Option<PathBuf> {
    let candidates = ["poster.jpg", "poster.png", "cover.jpg", "cover.png"];
    for name in candidates {
        let path = folder.join(name);
        if path.exists() {
            return Some(path);
        }
    }

    if let Some(stem) = video_path.file_stem().map(|s| s.to_string_lossy().to_string()) {
        for ext in ["jpg", "png", "jpeg", "webp"] {
            let path = folder.join(format!("{stem}.{ext}"));
            if path.exists() {
                return Some(path);
            }
        }
    }
    None
}

fn sanitize_title(title: &str) -> String {
    let replaced = title.replace('.', " ").replace('_', " ");
    let compact = replaced.split_whitespace().collect::<Vec<_>>().join(" ");
    if compact.is_empty() {
        String::from("Unknown Movie")
    } else {
        compact
    }
}

fn normalize(path: &Path) -> String {
    path.to_string_lossy().to_lowercase()
}

fn move_sidecar_poster_if_exists(source_dir: &Path, target_dir: &Path, stem: &str) -> Result<(), String> {
    for ext in ["jpg", "png", "jpeg", "webp"] {
        let src = source_dir.join(format!("{stem}.{ext}"));
        if !src.exists() {
            continue;
        }
        let dst = target_dir.join(format!("{stem}.{ext}"));
        if dst.exists() {
            continue;
        }
        fs::rename(&src, &dst).map_err(|e| {
            format!(
                "Failed to move sidecar poster from {} to {}: {e}",
                src.display(),
                dst.display()
            )
        })?;
    }
    Ok(())
}
