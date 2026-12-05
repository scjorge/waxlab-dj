// Phase 5: no panics in production code (tests may unwrap)
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]
#![windows_subsystem = "windows"]

#[macro_use]
extern crate log;

use anyhow::Error;
use clap::Parser;
use std::path::PathBuf;
use tao::dpi::{LogicalSize, Size};
use tao::event::{Event, StartCause, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Icon, Theme, WindowBuilder};
use waxlab_shared::Settings;
use wry::{WebContext, WebViewBuilder};

use waxlab_shared::{COMMIT, PORT, VERSION};
use waxlab_ui::StartContext;

fn main() {
    // Detached background transfer worker mode: branch BEFORE GUI/logging/macOS AppKit init
    // so no second Dock icon or console window appears while inheriting bundle permissions.
    if std::env::args().any(|a| a == "--transfer-worker") {
        let _ = waxlab_transfer::setup_worker_logging();
        let sync_cb: waxlab_transfer::SyncCallback = std::sync::Arc::new(|batch| {
            let _ = waxlab_ui::similarity::db::with_db(|db| {
                match batch.op {
                    waxlab_transfer::TransferOp::Copy | waxlab_transfer::TransferOp::Duplicate => {
                        db.sync_paths_copied(&batch.pairs);
                    }
                    waxlab_transfer::TransferOp::Move => {
                        db.sync_paths_moved(&batch.pairs);
                    }
                    waxlab_transfer::TransferOp::Delete | waxlab_transfer::TransferOp::DeletePermanent => {
                        db.sync_paths_deleted(&batch.deleted);
                    }
                }
                Ok(())
            });
        });
        if let Err(e) = waxlab_transfer::run_worker(None, Some(sync_cb)) {
            error!("Transfer worker exited with error: {e}");
            std::process::exit(1);
        }
        return;
    }

    // Setup 1T
    waxlab_shared::setup();
    let cli = Cli::parse();

    info!(
        "\n\nStarting WaxLab DJ v{VERSION} Commit: {COMMIT} OS: {}\n\n",
        std::env::consts::OS
    );

    // MacOS
    if !cli.server {
        old_macos_warning().ok();
    }

    // Start
    let context = StartContext {
        start_path: cli.path,
        server_mode: cli.server,
        expose: cli.expose,
        browser: cli.browser,
    };

    // Server mode
    if cli.server {
        if let Err(e) = waxlab_ui::start_all(context) {
            fatal("Failed to start servers", e);
        }
        return;
    }

    // GUI Mode
    std::thread::spawn(move || {
        if let Err(e) = waxlab_ui::start_all(context) {
            fatal("Failed to start servers", e);
        }
    });
    if let Err(e) = start_webview() {
        fatal("Failed to start the window", e);
    }
    waxlab_ui::shutdown_transfer_worker_if_idle();
    debug!("Exitting gracefully...");
}

/// A startup failure: logged, shown on the console, and the process ends with an error code
fn fatal(what: &str, e: impl std::fmt::Display) -> ! {
    error!("{what}: {e}");
    eprintln!("{what}: {e}");
    std::process::exit(1);
}

#[derive(Parser, Debug, Clone)]
#[clap(version)]
struct Cli {
    /// Start in server mode (no webview window)
    #[clap(short = 'S', long)]
    server: bool,

    /// Make the server listen on `0.0.0.0`
    #[clap(long)]
    expose: bool,

    /// Path to music files
    #[clap(short, long)]
    path: Option<String>,

    /// Open in browser
    #[clap(long)]
    browser: bool,

    /// Internal detached transfer worker mode
    #[clap(long, hide = true)]
    transfer_worker: bool,
}

/// Show warning for old macOS
#[cfg(target_os = "macos")]
fn old_macos_warning() -> Result<(), Error> {
    use native_dialog::DialogBuilder;

    // Get version
    let output = waxlab_media::output_with_timeout(
        waxlab_media::command("sw_vers").arg("-productVersion"),
        waxlab_media::HELPER_TIMEOUT,
    )?
    .stdout;
    let version = String::from_utf8(output)?;
    // Show warning
    if version.starts_with("10.") && !version.contains("10.15") {
        let server_version = DialogBuilder::message()
            .set_title("Unsupported version")
            .set_text("In order to use WaxLab DJ on older macOS, install a more recent browser like Google Chrome and set it as default browser. Click Yes to restart WaxLab DJ into server mode and open in browser, No to open normally.")
            .confirm()
            .show()?;

        if server_version {
            waxlab_media::output_with_timeout(
                waxlab_media::command("osascript").arg("-e").arg(format!(
                    "tell application \"Terminal\" to do script \"{} --server --browser\"",
                    std::env::args().next().unwrap_or_default()
                )),
                waxlab_media::HELPER_TIMEOUT,
            )
            .ok();
            std::process::exit(0);
        }
    }
    Ok(())
}

/// Show warning for old macOS
#[cfg(not(target_os = "macos"))]
fn old_macos_warning() -> Result<(), Error> {
    Ok(())
}

/// Start webview window
pub fn start_webview() -> Result<(), Error> {
    // Setup wry
    let event_loop = EventLoopBuilder::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let window = WindowBuilder::new()
        .with_title("WaxLab DJ")
        .with_min_inner_size(Size::Logical(LogicalSize::new(1150.0, 550.0)))
        .with_inner_size(Size::Logical(LogicalSize::new(1280.0, 720.0)))
        .with_resizable(true)
        .with_window_icon(Icon::from_rgba(include_bytes!("../../../assets/64x64.bin").to_vec(), 64, 64).ok())
        .with_theme(Some(Theme::Dark))
        .build(&event_loop)?;
    window.set_inner_size(Size::Logical(LogicalSize::new(1280.0, 720.0)));
    let mut context = WebContext::new(Some(Settings::get_folder()?.join("webview")));
    let p = proxy.clone();

    // Register menu for MacOS shortcuts to work
    #[cfg(target_os = "macos")]
    let _menu = {
        use muda::{Menu, PredefinedMenuItem, Submenu};
        let menu = Menu::new();

        let submenu = Submenu::new("Edit", true);
        submenu.append_items(&[
            &PredefinedMenuItem::undo(None),
            &PredefinedMenuItem::redo(None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::cut(None),
            &PredefinedMenuItem::copy(None),
            &PredefinedMenuItem::paste(None),
            &PredefinedMenuItem::select_all(None),
        ])?;

        menu.append(&submenu)?;
        menu.init_for_nsapp();
        debug!("Added menu");

        menu
    };

    // Configure
    let mut webview = WebViewBuilder::new_with_web_context(&mut context)
        // localhost, YouTube blocks most music videos embedded on IP origins
        .with_url(&format!("http://localhost:{}/", *PORT))
        .with_autoplay(true)
        .with_devtools(Settings::load().map(|s| s.devtools()).unwrap_or(false))
        .with_initialization_script("window.addEventListener('contextmenu', function(e) { e.preventDefault(); });")
        .with_ipc_handler(move |message| {
            let proxy = &p;
            if message.body() == "devtools" {
                proxy.send_event(CustomWindowEvent::DevTools).ok();
            }
            if message.body() == "exit" {
                proxy.send_event(CustomWindowEvent::Exit).ok();
            }
            if message.body() == "gc" {
                proxy.send_event(CustomWindowEvent::CollectGarbage).ok();
            }
        });

    // Windows webview2 does NOT support custom DnD, janky workaround
    if cfg!(target_os = "windows") {
        // Handler
        let proxy = proxy.clone();
        let handle_url = move |url: String| -> bool {
            debug!("Navigation/NewWindow to: {url}");
            if url.starts_with("file://") {
                let url = url.replace("file:///", "");
                let path = urlencoding::decode(&url)
                    .map(|r| r.to_string())
                    .unwrap_or(url)
                    .replace("/", "\\");
                proxy.send_event(CustomWindowEvent::DropFolder(path.into())).ok();
                return false;
            }
            true
        };

        // Register
        webview = webview.with_navigation_handler(handle_url.clone());
        webview = webview.with_new_window_req_handler(handle_url);
    }

    // Block any external file/folder drag-and-drop into the app
    webview = webview.with_drag_drop_handler(|_| true);

    // Non-linux Webview
    #[cfg(any(target_os = "windows", target_os = "macos", target_os = "ios", target_os = "android",))]
    let webview = webview.build(&window)?;

    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "ios", target_os = "android")))]
    let webview = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        let vbox = window
            .default_vbox()
            .ok_or_else(|| anyhow::anyhow!("the window has no GTK container"))?;
        webview.build_gtk(vbox)?
    };

    #[cfg(target_os = "macos")]
    let macos_guards = setup_macos_audio_guards(event_loop.create_proxy());

    // Event loop
    event_loop.run(move |event, _, control_flow| {
        #[cfg(target_os = "macos")]
        let _keep_macos_guards = &macos_guards;

        *control_flow = ControlFlow::Wait;

        match event {
            Event::NewEvents(StartCause::Init) => {
                debug!("Started webview!");
            }
            // Check for unsaved progress
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => match webview.evaluate_script("window.onWebviewEvent({\"action\": \"exit\"})") {
                Ok(_) => {}
                Err(e) => {
                    warn!("Failed to ask for exit: {e}");
                    *control_flow = ControlFlow::Exit;
                }
            },
            // Drop folder to client
            Event::UserEvent(CustomWindowEvent::DropFolder(path)) => {
                match webview.evaluate_script(&format!(
                    "window.onWebviewEvent({{\"action\": \"browse\", \"path\": \"{}\"}})",
                    path.to_string_lossy().replace("\\", "\\\\").replace("\"", "\\\"")
                )) {
                    Ok(_) => {}
                    Err(e) => error!("Failed executing JS on webview: {e}"),
                }
            }
            // macOS sleep wake / screen unlock -> notify WebAudio recovery
            Event::UserEvent(CustomWindowEvent::SystemWake) => {
                let _ = webview.evaluate_script("window.dispatchEvent(new Event('waxlab-system-wake'))");
            }
            // The UI dropped large audio buffers: reclaim them now instead of whenever JSC gets to it
            Event::UserEvent(CustomWindowEvent::CollectGarbage) => {
                #[cfg(target_os = "macos")]
                collect_webview_garbage(&webview);
            }
            // Open devtools
            Event::UserEvent(CustomWindowEvent::DevTools) => {
                webview.open_devtools();
            }
            // Exit from UI
            Event::UserEvent(CustomWindowEvent::Exit) => {
                debug!("Exitting webview loop...");
                *control_flow = ControlFlow::Exit;
            }
            _ => (),
        }
    });
}

/// WebKit frees dropped AudioBuffers (hundreds of MB in the Edit view) only when JSC runs a
/// full collection, which on an idle page can take minutes. Ask the web process for one.
#[cfg(target_os = "macos")]
fn collect_webview_garbage(webview: &wry::WebView) {
    use objc2::rc::Retained;
    use objc2::runtime::{AnyObject, Bool};
    use objc2::{msg_send, sel};
    use wry::WebViewExtMacOS;
    unsafe {
        let wv = webview.webview();
        let wv: &AnyObject = &*(Retained::as_ptr(&wv) as *const AnyObject);
        let config: *mut AnyObject = msg_send![wv, configuration];
        let Some(config) = config.as_ref() else { return };
        let pool: *mut AnyObject = msg_send![config, processPool];
        let Some(pool) = pool.as_ref() else { return };
        // Private SPI: guard with respondsToSelector so a WebKit without it is a no-op
        let supported: Bool = msg_send![pool, respondsToSelector: sel!(_garbageCollectJavaScriptObjectsForTesting)];
        if supported.as_bool() {
            let _: () = msg_send![pool, _garbageCollectJavaScriptObjectsForTesting];
        }
    }
}

#[cfg(target_os = "macos")]
fn setup_macos_audio_guards(proxy: tao::event_loop::EventLoopProxy<CustomWindowEvent>) -> Box<dyn std::any::Any> {
    use objc2_app_kit::{
        NSWorkspace, NSWorkspaceDidWakeNotification, NSWorkspaceScreensDidWakeNotification,
        NSWorkspaceSessionDidBecomeActiveNotification,
    };
    use objc2_foundation::{
        ns_string, NSActivityOptions, NSDistributedNotificationCenter, NSNotification, NSProcessInfo,
    };

    unsafe {
        // Prevent macOS App Nap from suspending timers / WebAudio helper process
        let activity = NSProcessInfo::processInfo().beginActivityWithOptions_reason(
            NSActivityOptions::UserInitiatedAllowingIdleSystemSleep,
            ns_string!("WaxLab DJ audio playback"),
        );

        let block = block2::RcBlock::new(move |_notif: std::ptr::NonNull<NSNotification>| {
            let _ = proxy.send_event(CustomWindowEvent::SystemWake);
        });

        let ws_center = NSWorkspace::sharedWorkspace().notificationCenter();
        let dist_center = NSDistributedNotificationCenter::defaultCenter();
        let mut observers = Vec::with_capacity(4);
        observers.push(ws_center.addObserverForName_object_queue_usingBlock(
            Some(NSWorkspaceDidWakeNotification),
            None,
            None,
            &block,
        ));
        observers.push(ws_center.addObserverForName_object_queue_usingBlock(
            Some(NSWorkspaceScreensDidWakeNotification),
            None,
            None,
            &block,
        ));
        observers.push(ws_center.addObserverForName_object_queue_usingBlock(
            Some(NSWorkspaceSessionDidBecomeActiveNotification),
            None,
            None,
            &block,
        ));
        observers.push(dist_center.addObserverForName_object_queue_usingBlock(
            Some(ns_string!("com.apple.screenIsUnlocked")),
            None,
            None,
            &block,
        ));

        Box::new((activity, observers, block))
    }
}

enum CustomWindowEvent {
    DropFolder(PathBuf),
    SystemWake,
    CollectGarbage,
    DevTools,
    Exit,
}
