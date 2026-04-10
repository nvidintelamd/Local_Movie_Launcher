import {
  appendClientLog,
  checkDiskNtfs,
  fileSrc,
  getMovies,
  openExternal,
  openLibraryFolder,
  openFolder,
  playMovie,
  scanLibrary,
  selectFolder
} from "./api.js";

const state = {
  allMovies: [],
  filtered: [],
  searchText: "",
  missingOnly: false,
  contextMovie: null,
  logs: []
};

const el = {
  menuBtn: document.getElementById("menuBtn"),
  drawer: document.getElementById("drawer"),
  drawerBackdrop: document.getElementById("drawerBackdrop"),
  logPanel: document.getElementById("logPanel"),
  libraryPathInput: document.getElementById("libraryPathInput"),
  pickFolderBtn: document.getElementById("pickFolderBtn"),
  refreshBtn: document.getElementById("refreshBtn"),
  searchInput: document.getElementById("searchInput"),
  missingToggleBtn: document.getElementById("missingToggleBtn"),
  statusBtn: document.getElementById("statusBtn"),
  grid: document.getElementById("grid"),
  contextMenu: document.getElementById("contextMenu"),
  menuPlayBtn: document.getElementById("menuPlayBtn"),
  menuOpenBtn: document.getElementById("menuOpenBtn"),
  menuCopyBtn: document.getElementById("menuCopyBtn")
};

boot();

async function boot() {
  bindGlobalErrorLogging();
  bindEvents();
  addLog("应用启动");
  reportClientLog("boot start");
  await loadInitialData();
  await autoRefreshLibrary();
  reportClientLog("boot done");
}

async function autoRefreshLibrary() {
  const folder = el.libraryPathInput.value.trim();
  if (folder) {
    addLog("自动刷新资料库");
    await onRefreshLibrary();
  }
}

function bindEvents() {
  el.menuBtn.addEventListener("click", toggleDrawer);
  el.drawerBackdrop.addEventListener("click", closeDrawer);

  el.pickFolderBtn.addEventListener("click", onPickFolder);
  el.refreshBtn.addEventListener("click", onRefreshLibrary);
  el.statusBtn.addEventListener("click", async () => {
    await openLibraryFolder().catch(showError);
  });

  el.searchInput.addEventListener("input", () => {
    state.searchText = el.searchInput.value.trim().toLowerCase();
    applyFilters();
    render();
  });

  el.missingToggleBtn.addEventListener("click", () => {
    state.missingOnly = !state.missingOnly;
    el.missingToggleBtn.setAttribute("aria-pressed", String(state.missingOnly));
    el.missingToggleBtn.textContent = `显示缺失海报电影：${state.missingOnly ? "开" : "关"}`;
    applyFilters();
    render();
  });

  document.addEventListener("click", () => hideContextMenu());
  document.addEventListener("contextmenu", (event) => {
    const inMovieCard = event.target && event.target.closest && event.target.closest(".movie-card");
    event.preventDefault();
    if (!inMovieCard) {
      hideContextMenu();
    }
  });
  window.addEventListener("blur", () => hideContextMenu());

  el.menuPlayBtn.addEventListener("click", async () => {
    if (!state.contextMovie) return;
    await playMovie(state.contextMovie.video_path).catch(showError);
    hideContextMenu();
  });

  el.menuOpenBtn.addEventListener("click", async () => {
    if (!state.contextMovie) return;
    await openFolder(state.contextMovie.folder).catch(showError);
    hideContextMenu();
  });

  el.menuCopyBtn.addEventListener("click", async () => {
    if (!state.contextMovie) return;
    await copyText(state.contextMovie.title);
    hideContextMenu();
  });
}

async function loadInitialData() {
  setStatus("正在加载");
  try {
    const result = await getMovies();
    state.allMovies = Array.isArray(result.movies) ? result.movies : [];
    applyFilters();
    render();

    el.libraryPathInput.value = result.movie_directory || "";
    setStatus(`共 ${state.filtered.length} 部电影`);
    addLog(`已加载 movies.json，条目 ${state.allMovies.length}`);

    if (result.movie_directory) {
      await checkCurrentFolderNtfs(result.movie_directory);
    }
  } catch (err) {
    showError(err);
  }
}

async function onPickFolder() {
  try {
    const selected = await selectFolder();
    if (selected) {
      el.libraryPathInput.value = selected;
      addLog(`已选择目录: ${selected}`);
      await checkCurrentFolderNtfs(selected);
    }
  } catch (err) {
    showError(err);
  }
}

async function onRefreshLibrary() {
  const folder = el.libraryPathInput.value.trim();
  if (!folder) {
    addLog("请先输入或选择资料库路径");
    setStatus("资料库路径为空");
    return;
  }

  await checkCurrentFolderNtfs(folder);
  setStatus("正在刷新资料库");
  addLog(`开始扫描: ${folder}`);
  reportClientLog(`refresh start folder=${folder}`);
  el.refreshBtn.disabled = true;

  try {
    const movies = await scanLibrary(folder);
    reportClientLog(`refresh scanLibrary returned count=${Array.isArray(movies) ? movies.length : -1}`);
    state.allMovies = Array.isArray(movies) ? movies : [];
    applyFilters();
    render();
    reportClientLog(`refresh render done filtered=${state.filtered.length}`);
    setStatus(`共 ${state.filtered.length} 部电影`);
    addLog(`扫描完成，写入 ${state.allMovies.length} 条记录`);
  } catch (err) {
    reportClientLog(`refresh error ${safeError(err)}`);
    showError(err);
  } finally {
    el.refreshBtn.disabled = false;
    reportClientLog("refresh finally");
  }
}

async function checkCurrentFolderNtfs(folder) {
  try {
    const result = await checkDiskNtfs(folder);
    if (!result) return;
    if (result.is_ntfs) {
      const fsName = result.file_system || "NTFS";
      addLog(`磁盘 ${result.drive_letter || ""}: 文件系统 ${fsName}`);
      return;
    }
    if (result.warning) {
      addMultiLineLog(result.warning);
    }
  } catch (err) {
    addLog(`NTFS 检测失败: ${safeError(err)}`);
  }
}

function applyFilters() {
  const q = state.searchText;
  state.filtered = state.allMovies.filter((movie) => {
    if (state.missingOnly && !movie.poster_missing) return false;
    if (!q) return true;
    return String(movie.title || "").toLowerCase().includes(q);
  });
}

function render() {
  el.grid.innerHTML = "";
  if (state.filtered.length === 0) {
    const empty = document.createElement("div");
    empty.className = "empty";
    empty.textContent = "没有符合条件的电影。";
    el.grid.appendChild(empty);
    return;
  }

  const fragment = document.createDocumentFragment();
  for (const movie of state.filtered) {
    fragment.appendChild(createMovieCard(movie));
  }
  el.grid.appendChild(fragment);
}

function createMovieCard(movie) {
  const card = document.createElement("article");
  card.className = "movie-card";
  card.title = movie.title;

  const posterWrap = document.createElement("div");
  posterWrap.className = "poster-wrap";

  const img = document.createElement("img");
  img.loading = "lazy";
  img.alt = movie.title;
  img.src = movie.poster_missing ? placeholderPoster(movie.title) : fileSrc(movie.poster_path);
  posterWrap.appendChild(img);

  if (movie.poster_missing) {
    const badge = document.createElement("span");
    badge.className = "no-poster-badge";
    badge.textContent = "No Poster";
    posterWrap.appendChild(badge);
  }

  const title = document.createElement("div");
  title.className = "movie-title";
  title.textContent = movie.title;

  card.appendChild(posterWrap);
  card.appendChild(title);

  posterWrap.addEventListener("click", async () => {
    await playMovie(movie.video_path).catch(showError);
  });

  title.addEventListener("click", async (event) => {
    event.stopPropagation();
    const keyword = `豆瓣 ${movie.title || ""}`.trim();
    const url = `https://www.baidu.com/s?wd=${encodeURIComponent(keyword)}`;
    await copyText(movie.title || "");
    await openExternal(url).catch(showError);
  });

  card.addEventListener("contextmenu", (event) => {
    event.preventDefault();
    state.contextMovie = movie;
    showContextMenu(event.clientX, event.clientY);
  });

  return card;
}

function toggleDrawer() {
  const open = !el.drawer.classList.contains("open");
  if (open) {
    el.drawer.classList.add("open");
    el.drawerBackdrop.classList.add("show");
  } else {
    closeDrawer();
  }
}

function closeDrawer() {
  el.drawer.classList.remove("open");
  el.drawerBackdrop.classList.remove("show");
}

function showContextMenu(x, y) {
  el.contextMenu.classList.remove("hidden");
  el.contextMenu.style.left = `${x}px`;
  el.contextMenu.style.top = `${y}px`;
}

function hideContextMenu() {
  el.contextMenu.classList.add("hidden");
  state.contextMovie = null;
}

async function copyText(value) {
  if (!value) return;
  try {
    await navigator.clipboard.writeText(value);
    setStatus("已复制电影标题");
  } catch (_) {
    const input = document.createElement("textarea");
    input.value = value;
    document.body.appendChild(input);
    input.select();
    document.execCommand("copy");
    document.body.removeChild(input);
    setStatus("已复制电影标题");
  }
}

function setStatus(message) {
  el.statusBtn.textContent = message;
}

function showError(error) {
  const msg = safeError(error);
  setStatus(msg);
  addLog(msg);
  reportClientLog(`showError ${msg}`);
}

function safeError(error) {
  return typeof error === "string" ? error : error?.toString?.() || "未知错误";
}

function addLog(text) {
  const stamp = new Date().toLocaleTimeString("zh-CN", { hour12: false });
  state.logs.push(`[${stamp}] ${text}`);
  if (state.logs.length > 200) {
    state.logs.shift();
  }
  renderLogs();
}

function bindGlobalErrorLogging() {
  window.addEventListener("beforeunload", () => {
    reportClientLog("window.beforeunload");
  });
  window.addEventListener("unload", () => {
    reportClientLog("window.unload");
  });

  window.addEventListener("error", (event) => {
    const msg = `window.error message=${event.message || ""} src=${event.filename || ""} line=${event.lineno || 0}`;
    reportClientLog(msg);
  });

  window.addEventListener("unhandledrejection", (event) => {
    const reason = safeError(event.reason);
    reportClientLog(`unhandledrejection reason=${reason}`);
  });
}

function reportClientLog(message) {
  appendClientLog(String(message)).catch(() => {});
}

function addMultiLineLog(content) {
  const lines = String(content).split("\n").map((v) => v.trim()).filter(Boolean);
  for (const line of lines) {
    addLog(line);
  }
}

function renderLogs() {
  el.logPanel.innerHTML = "";
  const recent = state.logs.slice(-120);
  for (const lineText of recent) {
    const row = document.createElement("div");
    row.className = "log-line";
    row.textContent = lineText;
    el.logPanel.appendChild(row);
  }
  el.logPanel.scrollTop = el.logPanel.scrollHeight;
}

function placeholderPoster(title) {
  const safeTitle = encodeXml((title || "No Poster").slice(0, 24));
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="400" height="600">
    <defs>
      <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
        <stop offset="0%" stop-color="#2a3442" />
        <stop offset="100%" stop-color="#141920" />
      </linearGradient>
    </defs>
    <rect width="100%" height="100%" fill="url(#g)" />
    <rect x="22" y="22" width="356" height="556" fill="none" stroke="#4f6078" stroke-width="2" />
    <text x="50%" y="45%" fill="#d7e6f8" font-family="Segoe UI, Tahoma, sans-serif" font-size="24" text-anchor="middle">No Poster</text>
    <text x="50%" y="52%" fill="#99aec8" font-family="Segoe UI, Tahoma, sans-serif" font-size="20" text-anchor="middle">${safeTitle}</text>
  </svg>`;
  return `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
}

function encodeXml(value) {
  return String(value)
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/\"/g, "&quot;")
    .replace(/'/g, "&apos;");
}
