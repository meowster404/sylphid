use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    thread,
};

use engine::{EngineBridgeHandle, EngineCommand, EngineEvent, cef::CefEngine};
use serde::{Deserialize, Serialize};
use storage::{
    BookmarkRecord, BrowserSettings, DownloadRecord, HistoryRecord, ProfileStore, load_settings,
    save_settings,
};

pub struct ServerContext {
    pub dist_root: PathBuf,
    pub bridge: EngineBridgeHandle,
    pub store: Mutex<ProfileStore>,
    pub settings_dir: Option<PathBuf>,
    pub settings: Mutex<BrowserSettings>,
    pub private_mode: bool,
    pub channel: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct IpcRequest {
    action: String,
    tab_id: Option<String>,
    url: Option<String>,
    muted: Option<bool>,
    full: Option<bool>,
    height: Option<i32>,
    x: Option<i32>,
    y: Option<i32>,
    panel: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct VersionPayload {
    sylphid_version: String,
    chromium_version: String,
    cef_version: String,
    engine_backend: String,
    channel: String,
    platform: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SettingsPayload {
    search_engine_id: String,
    first_run_complete: bool,
    home_url: String,
    tab_bar_position: String,
    theme: String,
}

impl From<&BrowserSettings> for SettingsPayload {
    fn from(s: &BrowserSettings) -> Self {
        Self {
            search_engine_id: s.search_engine_id.clone(),
            first_run_complete: s.first_run_complete,
            home_url: s.home_url.clone(),
            tab_bar_position: s.tab_bar_position.clone(),
            theme: s.theme.clone(),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SettingsPatch {
    search_engine_id: String,
    first_run_complete: bool,
    home_url: String,
    tab_bar_position: String,
    theme: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BootstrapPayload {
    settings: SettingsPayload,
    history: Vec<HistoryRecord>,
    bookmarks: Vec<BookmarkRecord>,
    downloads: Vec<DownloadRecord>,
    version_info: VersionPayload,
}

#[derive(Serialize)]
#[serde(tag = "type")]
enum EventPayload {
    #[serde(rename = "addressChanged", rename_all = "camelCase")]
    Address { tab_id: String, url: String },
    #[serde(rename = "titleChanged", rename_all = "camelCase")]
    Title { tab_id: String, title: String },
    #[serde(rename = "loadingStateChanged", rename_all = "camelCase")]
    LoadingState {
        tab_id: String,
        loading: bool,
        can_go_back: bool,
        can_go_forward: bool,
    },
    #[serde(rename = "openPanel", rename_all = "camelCase")]
    OpenPanel { panel: String },
}

impl From<EngineEvent> for EventPayload {
    fn from(e: EngineEvent) -> Self {
        match e {
            EngineEvent::AddressChanged { tab_id, url } => Self::Address { tab_id, url },
            EngineEvent::TitleChanged { tab_id, title } => Self::Title { tab_id, title },
            EngineEvent::LoadingStateChanged {
                tab_id,
                loading,
                can_go_back,
                can_go_forward,
            } => Self::LoadingState {
                tab_id,
                loading,
                can_go_back,
                can_go_forward,
            },
            EngineEvent::OpenPanel { panel } => Self::OpenPanel { panel },
        }
    }
}

fn find_ui_dist() -> Option<PathBuf> {
    let mut candidates = Vec::new();

    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        candidates.push(dir.join("ui"));
        candidates.push(dir.join("ui/dist"));
    }

    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("ui/dist"));
    }

    let manifest_dist = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ui/dist");
    candidates.push(manifest_dist);

    candidates
        .into_iter()
        .find(|p| p.join("index.html").is_file())
}

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") | Some("mjs") => "application/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("ico") => "image/x-icon",
        Some("woff2") => "font/woff2",
        Some("json") => "application/json; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn write_json_response(stream: &mut TcpStream, status: &str, body: &[u8]) {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body);
}

fn handle_api(method: &str, path: &str, body: &[u8], ctx: &ServerContext) -> (String, Vec<u8>) {
    match (method, path) {
        ("GET", "/api/bootstrap") => {
            let settings = ctx
                .settings
                .lock()
                .map(|s| SettingsPayload::from(&*s))
                .unwrap_or_else(|_| SettingsPayload::from(&BrowserSettings::default()));
            let (history, bookmarks, downloads) = match ctx.store.lock() {
                Ok(store) => (
                    store.list_history(200).unwrap_or_default(),
                    store.list_bookmarks().unwrap_or_default(),
                    store.list_downloads().unwrap_or_default(),
                ),
                Err(_) => (Vec::new(), Vec::new(), Vec::new()),
            };
            let payload = BootstrapPayload {
                settings,
                history,
                bookmarks,
                downloads,
                version_info: VersionPayload {
                    sylphid_version: env!("CARGO_PKG_VERSION").to_owned(),
                    chromium_version: "158.0.0".to_owned(),
                    cef_version: "158.1.0".to_owned(),
                    engine_backend: "cef".to_owned(),
                    channel: ctx.channel.clone(),
                    platform: updater::current_platform_key().to_owned(),
                },
            };
            let json = serde_json::to_vec(&payload).unwrap_or_else(|_| b"{}".to_vec());
            ("200 OK".to_owned(), json)
        }
        ("GET", "/api/events") => {
            let events: Vec<EventPayload> = ctx
                .bridge
                .drain_events()
                .into_iter()
                .map(EventPayload::from)
                .collect();
            let json = serde_json::to_vec(&events).unwrap_or_else(|_| b"[]".to_vec());
            ("200 OK".to_owned(), json)
        }
        ("POST", "/api/ipc") => {
            let Ok(req) = serde_json::from_slice::<IpcRequest>(body) else {
                return (
                    "400 Bad Request".to_owned(),
                    b"{\"error\":\"invalid json\"}".to_vec(),
                );
            };
            let tab_id = req.tab_id.unwrap_or_else(|| "tab-1".to_owned());
            let cmd = match req.action.as_str() {
                "openTab" => EngineCommand::OpenTab {
                    tab_id,
                    url: req.url.unwrap_or_else(|| "sylphid://newtab".to_owned()),
                },
                "navigate" => EngineCommand::Navigate {
                    tab_id,
                    url: req.url.unwrap_or_else(|| "sylphid://newtab".to_owned()),
                },
                "switchTab" => EngineCommand::SwitchTab { tab_id },
                "closeTab" => EngineCommand::CloseTab { tab_id },
                "goBack" => EngineCommand::GoBack { tab_id },
                "goForward" => EngineCommand::GoForward { tab_id },
                "reload" => EngineCommand::Reload { tab_id },
                "stopLoading" => EngineCommand::StopLoading { tab_id },
                "setMuted" => EngineCommand::SetMuted {
                    tab_id,
                    muted: req.muted.unwrap_or(false),
                },
                "setChromeFullScreen" => EngineCommand::SetChromeFullScreen {
                    full: req.full.unwrap_or(true),
                },
                "setChromeHeight" => EngineCommand::SetChromeHeight {
                    height: req.height.unwrap_or(82),
                },
                "showAppMenu" => EngineCommand::ShowAppMenu {
                    x: req.x.unwrap_or(1200),
                    y: req.y.unwrap_or(80),
                },
                "openPanel" => EngineCommand::OpenPanel {
                    panel: req.panel.unwrap_or_else(|| "history".to_owned()),
                },
                "minimizeWindow" => EngineCommand::MinimizeWindow,
                "maximizeOrRestoreWindow" => EngineCommand::MaximizeOrRestoreWindow,
                "closeWindow" => EngineCommand::CloseWindow,
                _ => {
                    return (
                        "400 Bad Request".to_owned(),
                        b"{\"error\":\"unknown action\"}".to_vec(),
                    );
                }
            };
            CefEngine::send_command(&ctx.bridge, cmd);
            ("200 OK".to_owned(), b"{\"ok\":true}".to_vec())
        }
        ("POST", "/api/storage/settings") => {
            let Ok(patch) = serde_json::from_slice::<SettingsPatch>(body) else {
                return (
                    "400 Bad Request".to_owned(),
                    b"{\"error\":\"invalid json\"}".to_vec(),
                );
            };
            if let Ok(mut guard) = ctx.settings.lock() {
                guard.search_engine_id = patch.search_engine_id;
                guard.first_run_complete = patch.first_run_complete;
                guard.home_url = patch.home_url;
                guard.tab_bar_position = patch.tab_bar_position;
                guard.theme = patch.theme;
                if !ctx.private_mode
                    && let Some(dir) = ctx.settings_dir.as_deref()
                {
                    let _ = save_settings(dir, &guard);
                }
            }
            ("200 OK".to_owned(), b"{\"ok\":true}".to_vec())
        }
        ("POST", "/api/storage/history") => {
            if let Ok(record) = serde_json::from_slice::<HistoryRecord>(body)
                && let Ok(store) = ctx.store.lock()
            {
                let _ = store.add_history(&record);
            }
            ("200 OK".to_owned(), b"{\"ok\":true}".to_vec())
        }
        ("DELETE", "/api/storage/history") => {
            #[derive(Deserialize)]
            struct DeleteHistory {
                id: Option<String>,
            }
            if let Ok(store) = ctx.store.lock() {
                if let Ok(req) = serde_json::from_slice::<DeleteHistory>(body)
                    && let Some(id) = req.id
                {
                    let _ = store.delete_history_entry(&id);
                } else {
                    let _ = store.clear_history();
                }
            }
            ("200 OK".to_owned(), b"{\"ok\":true}".to_vec())
        }
        ("POST", "/api/storage/bookmarks") => {
            if let Ok(record) = serde_json::from_slice::<BookmarkRecord>(body)
                && let Ok(store) = ctx.store.lock()
            {
                let _ = store.upsert_bookmark(&record);
            }
            ("200 OK".to_owned(), b"{\"ok\":true}".to_vec())
        }
        ("DELETE", "/api/storage/bookmarks") => {
            #[derive(Deserialize)]
            struct DeleteBookmark {
                url: String,
            }
            if let Ok(req) = serde_json::from_slice::<DeleteBookmark>(body)
                && let Ok(store) = ctx.store.lock()
            {
                let _ = store.delete_bookmark_by_url(&req.url);
            }
            ("200 OK".to_owned(), b"{\"ok\":true}".to_vec())
        }
        ("POST", "/api/storage/downloads") => {
            if let Ok(record) = serde_json::from_slice::<DownloadRecord>(body)
                && let Ok(store) = ctx.store.lock()
            {
                let _ = store.upsert_download(&record);
            }
            ("200 OK".to_owned(), b"{\"ok\":true}".to_vec())
        }
        _ => (
            "404 Not Found".to_owned(),
            b"{\"error\":\"not found\"}".to_vec(),
        ),
    }
}

fn handle_client(mut stream: TcpStream, ctx: &ServerContext) {
    let mut reader = BufReader::new(stream.try_clone().expect("clone tcp stream"));
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).is_err() || request_line.is_empty() {
        return;
    }

    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("GET");
    let raw_path = parts.next().unwrap_or("/");
    let clean_path = raw_path.split('?').next().unwrap_or("/");

    let mut content_length = 0usize;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).is_err() || line.trim().is_empty() {
            break;
        }
        if let Some((k, v)) = line.split_once(':')
            && k.trim().eq_ignore_ascii_case("content-length")
        {
            content_length = v.trim().parse().unwrap_or(0);
        }
    }

    let mut body = vec![0u8; content_length.min(1024 * 1024)];
    if !body.is_empty() {
        let _ = reader.read_exact(&mut body);
    }

    if clean_path.starts_with("/api/") {
        let (status, resp) = handle_api(method, clean_path, &body, ctx);
        write_json_response(&mut stream, &status, &resp);
        return;
    }

    let rel = if clean_path == "/" {
        "index.html"
    } else {
        clean_path.trim_start_matches('/')
    };

    if rel.contains("..") {
        let _ = stream.write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n");
        return;
    }

    let mut file_path = ctx.dist_root.join(rel);
    if !file_path.is_file() {
        file_path = ctx.dist_root.join("index.html");
    }

    match fs::read(&file_path) {
        Ok(file_body) => {
            let mime = content_type(&file_path);
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
                file_body.len()
            );
            let _ = stream.write_all(header.as_bytes());
            let _ = stream.write_all(&file_body);
        }
        Err(_) => {
            let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
        }
    }
}

/// Starts a loopback HTTP server serving `ui/dist/` and `/api/*` IPC/storage endpoints.
pub fn start_ui_server(
    bridge: EngineBridgeHandle,
    profile_dir: Option<&Path>,
    private_mode: bool,
    channel: &str,
) -> Option<String> {
    let dist_root = find_ui_dist()?;
    let store = if private_mode {
        ProfileStore::open_in_memory().ok()?
    } else if let Some(dir) = profile_dir {
        ProfileStore::open(dir).ok()?
    } else {
        ProfileStore::open_in_memory().ok()?
    };

    let settings_dir = if private_mode {
        None
    } else {
        profile_dir.map(Path::to_path_buf)
    };
    let settings = settings_dir
        .as_deref()
        .and_then(|d| load_settings(d).ok())
        .unwrap_or_default();

    let ctx = Arc::new(ServerContext {
        dist_root,
        bridge,
        store: Mutex::new(store),
        settings_dir,
        settings: Mutex::new(settings),
        private_mode,
        channel: channel.to_owned(),
    });

    let listener = TcpListener::bind("127.0.0.1:0").ok()?;
    let addr = listener.local_addr().ok()?;

    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let ctx = Arc::clone(&ctx);
            thread::spawn(move || handle_client(stream, &ctx));
        }
    });

    Some(format!("http://{addr}/"))
}
