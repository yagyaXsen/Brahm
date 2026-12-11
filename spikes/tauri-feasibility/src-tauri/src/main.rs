#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod speech;
mod voice_input;

use brahm_feasibility_core::{Error, Reminder, Store, SystemClock};
use serde::Serialize;
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    time::Duration,
};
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
    paused: AtomicBool,
    playback: Mutex<speech::Playback>,
    speech_change: Notify,
    tray_available: bool,
    voice: Mutex<voice_input::VoiceInput>,
}

#[derive(Serialize)]
struct Snapshot {
    reminders: Vec<Reminder>,
    active: Option<Reminder>,
    visual_status: &'static str,
    speech: &'static str,
    paused: bool,
    voice: voice_input::VoiceSnapshot,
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
        voice: runtime.voice.lock().map_err(|_| Error::Storage)?.snapshot(),
        speech: runtime
            .playback
            .lock()
            .map_err(|_| Error::Storage)?
            .status(),
        paused: runtime.paused.load(Ordering::Relaxed),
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
        runtime
            .playback
            .lock()
            .map_err(|_| Error::Storage)?
            .stop_owner((id, revision));
        if *active == Some((id, revision)) {
            runtime
                .voice
                .lock()
                .map_err(|_| Error::Storage)?
                .new_reminder();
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
fn dismiss(window: WebviewWindow, app: AppHandle, runtime: State<'_, Runtime>) -> Result<()> {
    voice_input::cancel(&app, &runtime)?;
    window.hide().map_err(|_| Error::InvalidInput)
}

fn set_pause(app: &AppHandle, runtime: &Runtime, paused: bool) -> Result<()> {
    // Serialize pause transitions with claims, including a driver pass already in progress.
    let _store = runtime.store.lock().map_err(|_| Error::Storage)?;
    runtime.paused.store(paused, Ordering::Relaxed);
    if paused {
        runtime.voice.lock().map_err(|_| Error::Storage)?.cancel();
        runtime.playback.lock().map_err(|_| Error::Storage)?.stop();
    }
    runtime.change.notify_one();
    changed(app);
    Ok(())
}

#[tauri::command]
fn set_paused(app: AppHandle, runtime: State<'_, Runtime>, paused: bool) -> Result<()> {
    set_pause(&app, &runtime, paused)
}

#[tauri::command]
fn speech_sample(app: AppHandle, runtime: State<'_, Runtime>) -> Result<()> {
    if runtime.paused.load(Ordering::Relaxed) {
        return Err(Error::InvalidInput);
    }
    runtime.voice.lock().map_err(|_| Error::Storage)?.cancel();
    play(
        &runtime,
        "Hey, it's time to solve your five DSA questions.",
        None,
    );
    changed(&app);
    Ok(())
}

#[tauri::command]
fn stop_speech(app: AppHandle, runtime: State<'_, Runtime>) -> Result<()> {
    runtime.playback.lock().map_err(|_| Error::Storage)?.stop();
    changed(&app);
    Ok(())
}

fn play(runtime: &Runtime, text: &str, owner: Option<(i64, i64)>) {
    if let Ok(mut playback) = runtime.playback.lock() {
        if playback.play(text, owner) {
            runtime.speech_change.notify_one();
        }
    }
}

async fn monitor_speech(app: AppHandle) {
    let runtime = app.state::<Runtime>();
    loop {
        runtime.speech_change.notified().await;
        loop {
            let ((running, updated, finished), generation) = match runtime.playback.lock() {
                Ok(mut playback) => (playback.poll(), playback.generation()),
                Err(_) => return,
            };
            if let Some(reminder) = finished {
                let handle = app.clone();
                let _ = app.run_on_main_thread(move || {
                    let runtime = handle.state::<Runtime>();
                    let current = runtime
                        .playback
                        .lock()
                        .is_ok_and(|playback| playback.generation() == generation);
                    if current {
                        voice_input::after_playback(&handle, reminder);
                    }
                });
            }
            if updated {
                changed(&app);
            }
            if !running {
                break;
            }
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
    }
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
        .inner_size(440.0, 410.0)
        .always_on_top(true)
        .visible(false)
        .focused(false)
        .build()
}

fn show_main(app: &AppHandle) {
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.unminimize();
        let _ = main.show();
        let _ = main.set_focus();
    }
}

fn install_tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Open diagnostics", true, None::<&str>)?;
    let hide = MenuItem::with_id(app, "hide", "Hide diagnostics", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit Brahm Feasibility", true, None::<&str>)?;
    let pause = MenuItem::with_id(app, "pause", "Pause reminders", true, None::<&str>)?;
    let resume = MenuItem::with_id(app, "resume", "Resume reminders", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &hide, &pause, &resume, &quit])?;
    let icon =
        tauri::image::Image::new_owned(include_bytes!("../icons/tray.rgba").to_vec(), 32, 32);
    TrayIconBuilder::with_id("brahm-tray")
        .menu(&menu)
        .icon(icon)
        .tooltip("Brahm Feasibility")
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show_main(app),
            "quit" => app.exit(0),
            "pause" | "resume" => {
                let _ = set_pause(app, &app.state::<Runtime>(), event.id().as_ref() == "pause");
            }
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
    let Ok(Some(item)) = store.awaiting(id, revision) else {
        return;
    };
    if let Ok(mut voice) = runtime.voice.lock() {
        voice.new_reminder();
    }
    if !runtime.paused.load(Ordering::Relaxed) {
        play(&runtime, &item.title, Some((id, revision)));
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
                if runtime.paused.load(Ordering::Relaxed) {
                    return Ok((vec![], 60));
                }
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
                paused: AtomicBool::new(false),
                playback: Mutex::default(),
                speech_change: Notify::new(),
                tray_available: tray,
                voice: Mutex::default(),
            });
            let handle = app.handle().clone();
            #[cfg(target_os = "macos")]
            voice_input::native::init(handle.clone());
            tauri::async_runtime::spawn(monitor_speech(handle.clone()));
            tauri::async_runtime::spawn(drive(handle));
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "overlay" {
                    api.prevent_close();
                    let _ = voice_input::cancel(window.app_handle(), &window.state::<Runtime>());
                    let _ = window.hide();
                } else if window.label() == "main" {
                    api.prevent_close();
                    if cfg!(target_os = "macos") && window.state::<Runtime>().tray_available {
                        let _ = window.hide();
                    } else {
                        let _ = window.minimize();
                    }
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
            set_paused,
            speech_sample,
            stop_speech,
            voice_input::voice_configure,
            voice_input::voice_start,
            voice_input::voice_submit,
            voice_input::voice_cancel,
            voice_input::voice_action,
            quit
        ])
        .build(tauri::generate_context!())
        .expect("build Brahm feasibility application")
        .run(|app, event| match event {
            tauri::RunEvent::Exit => {
                if let Ok(mut voice) = app.state::<Runtime>().voice.lock() {
                    voice.cancel();
                }
                if let Ok(mut playback) = app.state::<Runtime>().playback.lock() {
                    playback.stop();
                }
            }
            #[cfg(target_os = "macos")]
            tauri::RunEvent::Reopen {
                has_visible_windows: false,
                ..
            } => show_main(app),
            _ => {}
        });
}
