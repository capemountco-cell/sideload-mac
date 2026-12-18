//! Sideload for Windows: installs an .ipa on the iPhone plugged into this PC, signed with the
//! person's own Apple ID. One window (Windows' own WebView2) showing ui/index.html, driven by a
//! small server on 127.0.0.1 that runs the same engine as Sideload for Mac.
//!
//! Needs Apple's iPhone driver (Apple Mobile Device Service), which the free Apple Devices app
//! from the Microsoft Store (or iTunes) installs; the window says so when it's missing.

// No console window behind the app on Windows.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod server;

use std::time::Duration;

fn main() {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let _ = isideload::init();
    // Details go to %APPDATA%\Sideload\sideload.log, for when something needs looking into.
    let log = std::fs::File::create(server::data_dir().join("sideload.log")).ok();
    if let Some(log) = log {
        let _ = tracing::subscriber::set_global_default(
            tracing_subscriber::FmtSubscriber::builder()
                .with_writer(std::sync::Mutex::new(log))
                .with_ansi(false)
                .with_max_level(tracing::Level::INFO)
                .finish(),
        );
    }

    let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build().expect("tokio runtime");
    let (url, app) = match runtime.block_on(server::start()) {
        Ok(started) => started,
        Err(e) => {
            fatal(&format!("Sideload couldn't start: {e}"));
            return;
        }
    };
    tracing::info!("Sideload is at {url}");

    if std::env::var_os("SIDELOAD_NO_WINDOW").is_none() && open_window(&url) {
        return;
    }
    // No window (no WebView2 on this PC, or testing): the page opens in the browser, and
    // Sideload quits a while after the page stops asking for anything.
    if std::env::var_os("SIDELOAD_NO_WINDOW").is_none() {
        open_in_browser(&url);
    }
    println!("{url}");
    loop {
        std::thread::sleep(Duration::from_secs(5));
        let busy = matches!(app.phase(), "working" | "code");
        if !busy && app.last_seen.lock().unwrap().elapsed() > Duration::from_secs(120) {
            std::process::exit(0);
        }
    }
}

/// Shows Sideload in its own window. Returns false if no window could be made.
#[cfg(windows)]
fn open_window(url: &str) -> bool {
    use tao::{
        dpi::LogicalSize,
        event::{Event, WindowEvent},
        event_loop::{ControlFlow, EventLoop},
        platform::windows::IconExtWindows,
        window::{Icon, WindowBuilder},
    };
    use wry::{NewWindowResponse, WebContext, WebViewBuilder};

    let event_loop = EventLoop::new();
    let Ok(window) = WindowBuilder::new()
        .with_title("Sideload")
        .with_inner_size(LogicalSize::new(560.0, 820.0))
        .with_min_inner_size(LogicalSize::new(420.0, 560.0))
        .with_window_icon(Icon::from_resource(1, None).ok())
        .build(&event_loop)
    else {
        return false;
    };
    // WebView2 keeps its files in Sideload's own folder, not beside the program.
    let mut context = WebContext::new(Some(server::data_dir().join("WebView2")));
    let origin = url.split("/?").next().unwrap_or(url).to_string();
    let stay = origin.clone();
    let webview = WebViewBuilder::new_with_web_context(&mut context)
        .with_url(url)
        // Links to other sites (the Microsoft Store, Apple) open in the browser.
        .with_navigation_handler(move |to| {
            if to.starts_with(&stay) || to.starts_with("about:") || to.starts_with("data:") {
                true
            } else {
                open_in_browser(&to);
                false
            }
        })
        .with_new_window_req_handler(|to, _| {
            open_in_browser(&to);
            NewWindowResponse::Deny
        })
        .build(&window);
    let Ok(webview) = webview else {
        tracing::warn!("WebView2 isn't available; opening the browser instead");
        return false;
    };

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        let _ = &webview;
        if let Event::WindowEvent { event: WindowEvent::CloseRequested, .. } = event {
            *control_flow = ControlFlow::Exit;
            std::process::exit(0);
        }
    });
}

#[cfg(not(windows))]
fn open_window(_url: &str) -> bool {
    false
}

/// Opens a web address in the default browser.
fn open_in_browser(url: &str) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = std::process::Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

/// Tells the person something went wrong before any window could open.
fn fatal(message: &str) {
    tracing::error!("{message}");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("msg").args(["*", message]).creation_flags(0x0800_0000).status();
    }
    eprintln!("{message}");
}
