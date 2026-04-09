const { invoke, convertFileSrc } = window.__TAURI__.core;

export function getMovies() {
  return invoke("get_movies");
}

export function selectFolder() {
  return invoke("select_folder");
}

export function scanLibrary(movieDirectory) {
  return invoke("scan_library", { movieDirectory });
}

export function playMovie(videoPath) {
  return invoke("play_movie", { videoPath });
}

export function openFolder(folder) {
  return invoke("open_folder", { folder });
}

export function openExternal(url) {
  return invoke("open_external", { url });
}

export function openLibraryFolder() {
  return invoke("open_library_folder");
}

export function checkDiskNtfs(folder) {
  return invoke("check_disk_ntfs", { folder });
}

export function appendClientLog(message) {
  return invoke("append_client_log", { message });
}

export function fileSrc(path) {
  if (!path) return "";
  const normalized = String(path).replace(/\\/g, "/");
  return convertFileSrc(normalized, "asset");
}
