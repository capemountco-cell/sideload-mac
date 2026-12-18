//! The local server behind Sideload for Windows' window. The page (ui/index.html) talks to it
//! over 127.0.0.1 only, with a random token, and it drives the same engine as the Mac app.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::{
    Json, Router,
    body::Body,
    extract::{DefaultBodyLimit, Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sideload_engine::core::{self, Target};
use tokio::io::AsyncWriteExt;
use tokio::sync::mpsc;

const PAGE: &str = include_str!("../ui/index.html");
/// Where Windows' Credential Manager keeps the Apple ID password.
const PASSWORD_SERVICE: &str = "Sideload Apple ID";

#[derive(Serialize, Clone, Default)]
pub struct Job {
    /// idle, working, code, done or failed.
    phase: &'static str,
    status: String,
    progress: Option<f64>,
    /// Where Apple sent the code, while `phase` is "code".
    code_to: Option<String>,
    /// The last code was wrong: Apple wants it again.
    code_retry: bool,
    error: Option<String>,
}

#[derive(Serialize, Deserialize, Default)]
struct Settings {
    apple_id: Option<String>,
}

pub struct App {
    token: String,
    dir: PathBuf,
    job: Mutex<Job>,
    replies: Mutex<Option<mpsc::UnboundedSender<String>>>,
    task: Mutex<Option<tokio::task::JoinHandle<()>>>,
    ipa: Mutex<Option<PathBuf>>,
    /// When the page last asked for anything (to quit once a browser tab is closed).
    pub last_seen: Mutex<Instant>,
}

impl App {
    fn settings_path(&self) -> PathBuf {
        self.dir.join("settings.json")
    }
    fn settings(&self) -> Settings {
        std::fs::read(self.settings_path()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }
    fn save_settings(&self, s: &Settings) {
        let _ = std::fs::write(self.settings_path(), serde_json::to_vec_pretty(s).unwrap_or_default());
    }
    pub fn phase(&self) -> &'static str {
        self.job.lock().unwrap().phase
    }
    fn set_job(&self, f: impl FnOnce(&mut Job)) {
        let mut job = self.job.lock().unwrap();
        f(&mut job);
    }
}

/// Sideload's own folder: %APPDATA%\Sideload on Windows.
pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(std::env::temp_dir);
    let dir = base.join("Sideload");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// Starts the server on 127.0.0.1 and returns the page's address (with its token) and the app.
pub async fn start() -> std::io::Result<(String, Arc<App>)> {
    let dir = data_dir();
    let work = dir.join("work");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work)?;
    let app = Arc::new(App {
        token: uuid::Uuid::new_v4().simple().to_string(),
        dir,
        job: Mutex::new(Job { phase: "idle", ..Default::default() }),
        replies: Mutex::new(None),
        task: Mutex::new(None),
        ipa: Mutex::new(None),
        last_seen: Mutex::new(Instant::now()),
    });
    let port: u16 = std::env::var("SIDELOAD_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(0);
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    let url = format!("http://127.0.0.1:{}/?t={}", listener.local_addr()?.port(), app.token);

    let router = Router::new()
        .route("/", get(page))
        .route("/api/state", get(state))
        .route("/api/devices", get(devices))
        .route("/api/ipa", post(upload_ipa))
        .route("/api/icon", get(icon))
        .route("/api/install", post(install))
        .route("/api/reply", post(reply))
        .route("/api/cancel", post(cancel))
        .route("/api/forget", post(forget))
        .layer(DefaultBodyLimit::disable())
        .with_state(app.clone());
    tokio::spawn(async move {
        if let Err(e) = axum::serve(listener, router).await {
            tracing::error!("Server stopped: {e}");
        }
    });
    Ok((url, app))
}

#[derive(Deserialize)]
struct TokenQuery {
    t: Option<String>,
}

/// Only the page this program opened may use the API: it alone knows the token.
fn check(app: &App, headers: &HeaderMap, q: &TokenQuery) -> Result<(), StatusCode> {
    *app.last_seen.lock().unwrap() = Instant::now();
    let given = headers.get("x-sideload-token").and_then(|v| v.to_str().ok()).or(q.t.as_deref());
    if given == Some(app.token.as_str()) { Ok(()) } else { Err(StatusCode::FORBIDDEN) }
}

async fn page() -> Response {
    let mut r = Html(PAGE).into_response();
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    r
}

/// Is Apple's iPhone service (Apple Mobile Device Service on Windows) there to talk to?
async fn apple_service() -> bool {
    #[cfg(windows)]
    {
        tokio::time::timeout(Duration::from_secs(2), tokio::net::TcpStream::connect(("127.0.0.1", 27015)))
            .await
            .map(|r| r.is_ok())
            .unwrap_or(false)
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("USBMUXD_SOCKET_ADDRESS").is_some() || std::path::Path::new("/var/run/usbmuxd").exists()
    }
}

async fn state(State(app): State<Arc<App>>, headers: HeaderMap, Query(q): Query<TokenQuery>) -> Result<Json<Value>, StatusCode> {
    check(&app, &headers, &q)?;
    let settings = app.settings();
    let password_saved = settings
        .apple_id
        .as_deref()
        .map(|id| keyring::Entry::new(PASSWORD_SERVICE, id).and_then(|e| e.get_password()).is_ok())
        .unwrap_or(false);
    let job = app.job.lock().unwrap().clone();
    Ok(Json(json!({
        "job": job,
        "apple_id": settings.apple_id,
        "password_saved": password_saved,
        "service": apple_service().await,
        "windows": cfg!(windows),
        "version": env!("CARGO_PKG_VERSION"),
    })))
}

async fn devices(State(app): State<Arc<App>>, headers: HeaderMap, Query(q): Query<TokenQuery>) -> Result<Json<Value>, StatusCode> {
    check(&app, &headers, &q)?;
    if !apple_service().await {
        return Ok(Json(json!({"devices": [], "service": false})));
    }
    match tokio::time::timeout(Duration::from_secs(10), core::list_devices()).await {
        Ok(Ok(mut v)) => {
            v["service"] = json!(true);
            Ok(Json(v))
        }
        Ok(Err(e)) => Ok(Json(json!({"devices": [], "service": true, "error": e}))),
        Err(_) => Ok(Json(json!({"devices": [], "service": true, "error": "The iPhone didn't answer in time."}))),
    }
}

#[derive(Deserialize)]
struct UploadQuery {
    t: Option<String>,
    name: Option<String>,
}

/// The chosen .ipa, streamed from the page into Sideload's work folder; answers with its
/// name, version and size (its icon is at /api/icon).
async fn upload_ipa(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
    Query(q): Query<UploadQuery>,
    body: Body,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    check(&app, &headers, &TokenQuery { t: q.t.clone() }).map_err(|s| (s, Json(json!({"error": "Not allowed."}))))?;
    let fail = |m: String| (StatusCode::BAD_REQUEST, Json(json!({"error": m})));
    if app.job.lock().unwrap().phase == "working" || app.job.lock().unwrap().phase == "code" {
        return Err(fail("Wait for the current install to finish.".into()));
    }
    let work = app.dir.join("work");
    let id = uuid::Uuid::new_v4().simple().to_string();
    let path = work.join(format!("{id}.ipa"));
    let mut file = tokio::fs::File::create(&path).await.map_err(|e| fail(format!("Couldn't save the app file: {e}")))?;
    let mut stream = body.into_data_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| fail(format!("The app file didn't arrive whole: {e}")))?;
        file.write_all(&chunk).await.map_err(|e| fail(format!("Couldn't save the app file: {e}")))?;
    }
    file.flush().await.map_err(|e| fail(e.to_string()))?;
    drop(file);

    // The icon goes beside the file first, so a file that turns out unusable leaves the
    // previous app (and its icon) as it was.
    let new_icon = work.join(format!("{id}.png"));
    let (ipa, icon_path) = (path.clone(), new_icon.clone());
    let info = tokio::task::spawn_blocking(move || core::app_info(&ipa, &icon_path))
        .await
        .map_err(|e| fail(e.to_string()))?;
    let mut info = match info {
        Ok(v) => v,
        Err(e) => {
            let _ = std::fs::remove_file(&path);
            let _ = std::fs::remove_file(&new_icon);
            return Err(fail(e));
        }
    };
    let icon = work.join("icon.png");
    let _ = std::fs::remove_file(&icon);
    let _ = std::fs::rename(&new_icon, &icon);
    // The previous file isn't needed any more.
    if let Some(old) = app.ipa.lock().unwrap().replace(path) {
        let _ = std::fs::remove_file(old);
    }
    info["file_name"] = json!(q.name.unwrap_or_default());
    info["has_icon"] = json!(icon.exists());
    Ok(Json(info))
}

async fn icon(State(app): State<Arc<App>>, headers: HeaderMap, Query(q): Query<TokenQuery>) -> Result<Response, StatusCode> {
    check(&app, &headers, &q)?;
    let bytes = tokio::fs::read(app.dir.join("work").join("icon.png")).await.map_err(|_| StatusCode::NOT_FOUND)?;
    Ok(([(header::CONTENT_TYPE, "image/png"), (header::CACHE_CONTROL, "no-store")], bytes).into_response())
}

#[derive(Deserialize)]
struct InstallRequest {
    apple_id: String,
    /// Empty: use the password saved for this Apple ID.
    #[serde(default)]
    password: String,
    #[serde(default)]
    remember: bool,
    #[serde(default)]
    udids: Vec<String>,
}

async fn install(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
    Query(q): Query<TokenQuery>,
    Json(req): Json<InstallRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    check(&app, &headers, &q).map_err(|s| (s, Json(json!({"error": "Not allowed."}))))?;
    let fail = |m: &str| (StatusCode::BAD_REQUEST, Json(json!({"error": m})));
    {
        let phase = app.job.lock().unwrap().phase;
        if phase == "working" || phase == "code" {
            return Err(fail("An install is already running."));
        }
    }
    let Some(ipa) = app.ipa.lock().unwrap().clone() else { return Err(fail("Choose an app file first.")) };
    let apple_id = req.apple_id.trim().to_string();
    if !apple_id.contains('@') {
        return Err(fail("Enter your Apple ID email."));
    }
    let password = if req.password.is_empty() {
        keyring::Entry::new(PASSWORD_SERVICE, &apple_id)
            .and_then(|e| e.get_password())
            .map_err(|_| fail("Enter your Apple ID password."))?
    } else {
        req.password.clone()
    };
    let mut settings = app.settings();
    if req.remember || settings.apple_id.as_deref() == Some(apple_id.as_str()) {
        if !req.password.is_empty() {
            if let Err(e) = keyring::Entry::new(PASSWORD_SERVICE, &apple_id).and_then(|e| e.set_password(&password)) {
                tracing::warn!("Couldn't save the password: {e}");
            }
        }
        settings.apple_id = Some(apple_id.clone());
        app.save_settings(&settings);
    }

    let (tx, rx) = mpsc::unbounded_channel::<String>();
    *app.replies.lock().unwrap() = Some(tx);
    app.set_job(|j| *j = Job { phase: "working", status: "Starting…".into(), ..Default::default() });

    let events = app.clone();
    let emit: Arc<dyn Fn(Value) + Send + Sync> = Arc::new(move |v: Value| {
        events.set_job(|j| match v["event"].as_str() {
            Some("status") => {
                j.phase = "working";
                j.status = v["text"].as_str().unwrap_or_default().to_string();
            }
            Some("progress") => {
                if let Some(p) = v["value"].as_f64() {
                    let p = if p > 1.0 { p / 100.0 } else { p };
                    j.progress = Some(p.clamp(0.0, 1.0));
                }
            }
            Some("code") => {
                j.phase = "code";
                j.code_to = v["to"].as_str().map(str::to_string);
                j.code_retry = v["retry"].as_bool().unwrap_or(false);
            }
            Some("done") => {
                j.phase = "done";
                j.progress = Some(1.0);
            }
            Some("error") => {
                j.phase = "failed";
                j.error = v["message"].as_str().map(str::to_string);
            }
            _ => {}
        })
    });
    let done = app.clone();
    let handle = tokio::spawn(async move {
        let result = core::install(
            ipa,
            apple_id,
            password,
            Target::Usbmuxd { pairing_into_app: false, mailbox_key: None, udids: req.udids },
            emit,
            Arc::new(tokio::sync::Mutex::new(rx)),
        )
        .await;
        done.set_job(|j| match result {
            Ok(()) => {
                j.phase = "done";
                j.progress = Some(1.0);
            }
            Err(message) => {
                j.phase = "failed";
                j.error = Some(message);
            }
        });
        *done.replies.lock().unwrap() = None;
    });
    *app.task.lock().unwrap() = Some(handle);
    Ok(Json(json!({"ok": true})))
}

/// The answer to Apple's code question: {"code":"123456"}, {"resend":true} or {"devices":true}.
async fn reply(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
    Query(q): Query<TokenQuery>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, StatusCode> {
    check(&app, &headers, &q)?;
    let sent = app.replies.lock().unwrap().as_ref().map(|tx| tx.send(body.to_string()).is_ok()).unwrap_or(false);
    if sent {
        app.set_job(|j| {
            j.phase = "working";
            j.status = if body.get("code").is_some() { "Checking the code…".into() } else { "Asking Apple for a new code…".into() };
            j.code_to = None;
        });
    }
    Ok(Json(json!({"ok": sent})))
}

async fn cancel(State(app): State<Arc<App>>, headers: HeaderMap, Query(q): Query<TokenQuery>) -> Result<Json<Value>, StatusCode> {
    check(&app, &headers, &q)?;
    if let Some(task) = app.task.lock().unwrap().take() {
        task.abort();
    }
    *app.replies.lock().unwrap() = None;
    app.set_job(|j| *j = Job { phase: "idle", ..Default::default() });
    Ok(Json(json!({"ok": true})))
}

/// Removes the saved Apple ID and its password from this PC.
async fn forget(State(app): State<Arc<App>>, headers: HeaderMap, Query(q): Query<TokenQuery>) -> Result<Json<Value>, StatusCode> {
    check(&app, &headers, &q)?;
    let mut settings = app.settings();
    if let Some(id) = settings.apple_id.take() {
        if let Ok(entry) = keyring::Entry::new(PASSWORD_SERVICE, &id) {
            let _ = entry.delete_credential();
        }
    }
    app.save_settings(&settings);
    Ok(Json(json!({"ok": true})))
}
