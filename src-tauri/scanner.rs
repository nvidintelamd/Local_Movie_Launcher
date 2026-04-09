use std::{
    collections::VecDeque,
    fs,
    path::{Path, PathBuf},
};

const SUPPORTED_EXTS: [&str; 5] = ["mkv", "mp4", "avi", "mov", "rmvb"];

pub fn scan_video_paths(movie_directory: &Path) -> Result<Vec<PathBuf>, String> {
    if !movie_directory.exists() {
        return Err(format!(
            "Movie directory does not exist: {}",
            movie_directory.display()
        ));
    }
    if !movie_directory.is_dir() {
        return Err(format!("Path is not a folder: {}", movie_directory.display()));
    }

    let mut items = Vec::new();
    let mut queue = VecDeque::new();
    queue.push_back(movie_directory.to_path_buf());

    while let Some(dir) = queue.pop_front() {
        let read_dir = match fs::read_dir(&dir) {
            Ok(v) => v,
            Err(_) => continue,
        };

        for entry in read_dir {
            let entry = match entry {
                Ok(v) => v,
                Err(_) => continue,
            };

            let path = entry.path();

            let file_type = match entry.file_type() {
                Ok(v) => v,
                Err(_) => continue,
            };

            if file_type.is_dir() {
                // Avoid recursive loops from directory symlinks/reparse points.
                if file_type.is_symlink() {
                    continue;
                }
                queue.push_back(path);
                continue;
            }

            if !file_type.is_file() {
                continue;
            }

            if has_supported_extension(&path) {
                items.push(path);
            }
        }
    }

    items.sort_by(|a, b| a.to_string_lossy().cmp(&b.to_string_lossy()));
    Ok(items)
}

fn has_supported_extension(path: &Path) -> bool {
    let ext = match path.extension() {
        Some(v) => v.to_string_lossy().to_lowercase(),
        None => String::new(),
    };
    SUPPORTED_EXTS.iter().any(|supported| *supported == ext)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supports_video_extensions_case_insensitive() {
        let p1 = PathBuf::from("a/b/test.MKV");
        let p2 = PathBuf::from("a/b/test.txt");
        assert!(has_supported_extension(&p1));
        assert!(!has_supported_extension(&p2));
    }
}
