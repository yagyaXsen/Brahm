#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use brahm_feasibility_core::{Error, Reminder, Store, SystemClock};
use serde::Serialize;
use std::{sync::Mutex, time::Duration};
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    WindowEvent,
};
use tokio::sync::Notify;

type Result<T> = std::result::Result<T, Error>;

struct Runtime {
    store: Mutex<Store<SystemClock>>,
    active: Mutex<Option<(i64, i64)>>,
    feedback: Mutex<&'static str>,
    change: Notify,
}

#[derive(Serialize)]
struct Snapshot {
    reminders: Vec<Reminder>,
    active: Option<Reminder>,
    visual_status: &'static str,
    speech: &'static str,
}

#[tauri::command]
fn snapshot(window: WebviewWindow, runtime: State<'_, Runtime>) -> Result<Snapshot> {
    let active = *runtime.active.lock().map_err(|_| Error::Storage)?;
    let visual_status = *runtime.feedback.lock().map_err(|_| Error::Storage)?;
    let store = runtime.store.lock().map_err(|_| Error::Storage)?;
    Ok(Snapshot {
        reminders: if window.label() == "main" {
            store.list()?
        } else {
            vec![]
        },
        active: active
            .map(|(id, revision)| store.awaiting(id, revision))
            .transpose()?
            .flatten(),
        visual_status,
        speech: "Unavailable in this build; visual delivery only",
    })
}

#[tauri::command]
fn create_sample(
    app: AppHandle,
    runtime: State<'_, Runtime>,
    title: String,
    delay_seconds: i64,
) -> Result<i64> {
    let id = runtime
        .store
        .lock()
        .map_err(|_| Error::Storage)?
        .create(&title, delay_seconds)?;
    runtime.change.notify_one();
    changed(&app);
    Ok(id)
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "snake_case")]
enum Action {
    Complete,
    Snooze,
}

#[tauri::command]
fn act(
    app: AppHandle,
    window: WebviewWindow,
    runtime: State<'_, Runtime>,
    id: i64,
    revision: i64,
    action: Action,
) -> Result<()> {
    {
        let mut active = runtime.active.lock().map_err(|_| Error::Storage)?;
        if window.label() == "overlay" && *active != Some((id, revision)) {
            return Err(Error::StaleRevision);
        }
        let mut store = runtime.store.lock().map_err(|_| Error::Storage)?;
        match action {
            Action::Complete => store.complete(id, revision)?,
            Action::Snooze => store.snooze(id, revision)?,
        }
        if *active == Some((id, revision)) {
            *active = None;
            if let Some(panel) = app.get_webview_window("overlay") {
                let _ = panel.hide();
            }
        }
    }
    runtime.change.notify_one();
    changed(&app);
    Ok(())
}

#[tauri::command]
fn reconcile(runtime: State<'_, Runtime>) {
    runtime.change.notify_one();
}

#[tauri::command]
fn dismiss(window: WebviewWindow) -> Result<()> {
    window.hide().map_err(|_| Error::InvalidInput)
}

#[tauri::command]
fn quit(app: AppHandle) {
    app.exit(0);
}

fn changed(app: &AppHandle) {
    let _ = app.emit("reminders-changed", ());
}

#[tauri::command]
async fn open_overlay(app: AppHandle, runtime: State<'_, Runtime>) -> Result<()> {
    let active = *runtime.active.lock().map_err(|_| Error::Storage)?;
    if active.is_none() {
        return Err(Error::InvalidInput);
    }
    let panel = app
        .get_webview_window("overlay")
        .ok_or(Error::InvalidInput)?;
    panel
        .show()
        .and_then(|_| panel.set_focus())
        .map_err(|_| Error::InvalidInput)
}

fn overlay(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    if let Some(panel) = app.get_webview_window("overlay") {
        return Ok(panel);
    }
    WebviewWindowBuilder::new(app, "overlay", WebviewUrl::App("index.html".into()))
        .title("Brahm Reminder")
        .inner_size(400.0, 270.0)
        .always_on_top(true)
        .visible(false)
        .focused(false)
        .build()
}

fn show_main(app: &AppHandle) {
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.show();
        let _ = main.set_focus();
    }
}

fn install_tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Open diagnostics", true, None::<&str>)?;
    let hide = MenuItem::with_id(app, "hide", "Hide diagnostics", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit Brahm Feasibility", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &hide, &quit])?;
    let icon =
        tauri::image::Image::new_owned(include_bytes!("../icons/tray.rgba").to_vec(), 32, 32);
    TrayIconBuilder::with_id("brahm-tray")
        .menu(&menu)
        .icon(icon)
        .tooltip("Brahm Feasibility")
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show_main(app),
            "quit" => app.exit(0),
            "hide" => {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.hide();
                }
            }
            _ => {}
        })
        .build(app)?;
    Ok(())
}

fn show_claim(app: &AppHandle, id: i64, revision: i64) {
    let runtime = app.state::<Runtime>();
    let Ok(mut active) = runtime.active.lock() else {
        return;
    };
    let Ok(store) = runtime.store.lock() else {
        return;
    };
    if !matches!(store.awaiting(id, revision), Ok(Some(_))) {
        return;
    }
    *active = Some((id, revision));
    drop(store);
    drop(active);
    let status = if overlay(app).and_then(|panel| panel.show()).is_ok() {
        "Overlay requested; additional due items remain in the list"
    } else {
        "Overlay unavailable; use the main reminder list"
    };
    if let Ok(mut feedback) = runtime.feedback.lock() {
        *feedback = status;
    }
    changed(app);
}

async fn drive(app: AppHandle) {
    let runtime = app.state::<Runtime>();
    loop {
        let pass = runtime
            .store
            .lock()
            .map_err(|_| Error::Storage)
            .and_then(|mut store| {
                let claims = store.reconcile()?;
                Ok((claims, store.next_wait_seconds()?))
            });
        let wait = match pass {
            Ok((claims, wait)) => {
                if let Some(claim) = claims.first() {
                    let app_for_panel = app.clone();
                    let (id, revision) = (claim.id, claim.revision);
                    let _ =
                        app.run_on_main_thread(move || show_claim(&app_for_panel, id, revision));
                } else {
                    changed(&app);
                }
                wait
            }
            Err(_) => {
                if let Ok(mut feedback) = runtime.feedback.lock() {
                    *feedback = "SQLite reconciliation failed; no delivery attempted";
                }
                changed(&app);
                60
            }
        };
        tokio::select! {
            _ = runtime.change.notified() => {},
            _ = tokio::time::sleep(Duration::from_secs(wait.max(1))) => {},
        }
    }
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let path = app.path().app_local_data_dir()?;
            std::fs::create_dir_all(&path)?;
            let store = Store::open(path.join("tauri-feasibility.sqlite"), SystemClock)
                .map_err(|_| std::io::Error::other("Could not open the feasibility database"))?;
            let tray = install_tray(app.handle()).is_ok();
            app.manage(Runtime {
                store: Mutex::new(store),
                active: Mutex::new(None),
                feedback: Mutex::new(if tray {
                    "Tray created; use its Hide and Open actions to test background delivery"
                } else {
                    "Tray unavailable; keep the main window open"
                }),
                change: Notify::new(),
            });
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(drive(handle));
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "overlay" {
                    api.prevent_close();
                    let _ = window.hide();
                } else if window.label() == "main" {
                    // Explicit close keeps a normal discoverable taskbar/dock surface.
                    api.prevent_close();
                    let _ = window.minimize();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            snapshot,
            create_sample,
            act,
            reconcile,
            open_overlay,
            dismiss,
            quit
        ])
        .run(tauri::generate_context!())
        .expect("run Brahm feasibility application");
}
