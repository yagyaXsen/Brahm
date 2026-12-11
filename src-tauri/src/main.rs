#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod platform;
mod reply;
mod speech;

use brahm_reminders::{
    Action, Activity, Draft, Error, Reminder, Result, Setting, Settings, Store, Voice,
};
use serde::{Deserialize, Serialize};
use std::{
    sync::Mutex,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow, WindowEvent};
use tokio::sync::Notify;

const HAS_SPEECH: bool = cfg!(target_os = "macos");

struct Runtime {
    store: Mutex<Store>,
    delivery: Mutex<Delivery>,
    changed: Notify,
    speaking: Notify,
    tray: bool,
}

#[derive(Default)]
struct Delivery {
    active: Option<Target>,
    playback: speech::Playback,
    reply: reply::Reply,
}

#[derive(Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Target {
    id: i64,
    revision: i64,
}

impl From<&Reminder> for Target {
    fn from(item: &Reminder) -> Self {
        Self {
            id: item.id,
            revision: item.revision,
        }
    }
}

#[derive(Serialize)]
struct Snapshot {
    items: Vec<Reminder>,
    activity: Vec<Activity>,
    active: Option<Reminder>,
    settings: Settings,
    tray: bool,
    platform: &'static str,
    speech_supported: bool,
    speech_status: &'static str,
    voice_state: reply::VoiceState,
    review: Option<String>,
    now: i64,
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

fn emit(app: &AppHandle) {
    let _ = app.emit("brahm-changed", ());
}

#[tauri::command]
fn snapshot(window: WebviewWindow, state: State<'_, Runtime>) -> Result<Snapshot> {
    let store = state.store.lock().map_err(|_| Error::Storage)?;
    let delivery = state.delivery.lock().map_err(|_| Error::Storage)?;
    let main = window.label() == "main";
    let active = match delivery.active {
        Some(t) => store.get(t.id)?.filter(|r| r.revision == t.revision),
        None => None,
    };
    Ok(Snapshot {
        items: if main { store.list()? } else { vec![] },
        activity: if main { store.activity()? } else { vec![] },
        active,
        settings: store.settings()?,
        tray: state.tray,
        platform: std::env::consts::OS,
        speech_supported: HAS_SPEECH,
        speech_status: delivery.playback.status(),
        voice_state: if !store.settings()?.speech
            && matches!(
                delivery.reply.visible_state(&delivery.playback),
                reply::VoiceState::Idle
            ) {
            reply::VoiceState::Muted
        } else {
            delivery.reply.visible_state(&delivery.playback)
        },
        review: delivery.reply.review_label(),
        now: now(),
    })
}

#[tauri::command]
fn save(
    app: AppHandle,
    state: State<'_, Runtime>,
    target: Option<Target>,
    draft: Draft,
    series: bool,
) -> Result<()> {
    let mut store = state.store.lock().map_err(|_| Error::Storage)?;
    store.save(target.map(|t| (t.id, t.revision)), draft, series, now())?;
    refresh_delivery(&app, &state, &store)?;
    state.changed.notify_one();
    emit(&app);
    Ok(())
}

fn refresh_delivery(app: &AppHandle, state: &Runtime, store: &Store) -> Result<()> {
    let mut delivery = state.delivery.lock().map_err(|_| Error::Storage)?;
    if let Some(old) = delivery.active {
        if store
            .get(old.id)?
            .is_none_or(|item| item.revision != old.revision)
        {
            delivery.active = None;
            delivery.reply.cancel();
            delivery.playback.stop_owner((old.id, old.revision));
            if let Some(w) = app.get_webview_window("overlay") {
                let _ = w.hide();
            }
        }
    }
    Ok(())
}

#[tauri::command]
fn act(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, Runtime>,
    target: Target,
    action: Action,
) -> Result<()> {
    let mut store = state.store.lock().map_err(|_| Error::Storage)?;
    if window.label() == "overlay" {
        let delivery = state.delivery.lock().map_err(|_| Error::Storage)?;
        if delivery.active != Some(target) {
            return Err(Error::StaleRevision);
        }
        if matches!(action, Action::Delete { .. } | Action::Undo) {
            return Err(Error::InvalidInput);
        }
    }
    store.act(target.id, target.revision, action, now())?;
    refresh_delivery(&app, &state, &store)?;
    state.changed.notify_one();
    emit(&app);
    Ok(())
}

#[tauri::command]
fn configure(app: AppHandle, state: State<'_, Runtime>, setting: Setting) -> Result<()> {
    if !HAS_SPEECH
        && matches!(setting, Setting::Mode(m) if m != brahm_reminders::VoiceMode::OutputOnly)
    {
        return Err(Error::Unsupported);
    }
    let cut = matches!(
        &setting,
        Setting::Pause(Some(_))
            | Setting::Speech(false)
            | Setting::Mode(_)
            | Setting::QuietStart(_)
            | Setting::QuietEnd(_)
            | Setting::QuietDays(_)
    );
    state
        .store
        .lock()
        .map_err(|_| Error::Storage)?
        .configure(setting, now())?;
    if cut {
        cancel_audio(&state)?;
    }
    state.changed.notify_one();
    emit(&app);
    Ok(())
}

#[tauri::command]
fn voices(state: State<'_, Runtime>) -> Result<Vec<Voice>> {
    Ok(state
        .delivery
        .lock()
        .map_err(|_| Error::Storage)?
        .playback
        .voices())
}

#[tauri::command]
fn preview(app: AppHandle, state: State<'_, Runtime>, voice: Option<String>) -> Result<()> {
    let settings = state.store.lock().map_err(|_| Error::Storage)?.settings()?;
    let mut delivery = state.delivery.lock().map_err(|_| Error::Storage)?;
    if delivery.playback.is_active() || delivery.reply.busy() {
        return Err(Error::InvalidInput);
    }
    if !HAS_SPEECH {
        return Err(Error::Unsupported);
    }
    if voice.as_ref().is_some_and(|id| {
        !delivery
            .playback
            .voices()
            .iter()
            .any(|installed| installed.id == *id)
    }) {
        return Err(Error::InvalidInput);
    }
    play(
        &state,
        &mut delivery,
        "It's time for your daily coding practice.",
        None,
        voice.as_deref().or(settings.voice.as_deref()),
        settings.rate,
    );
    emit(&app);
    Ok(())
}

fn play(
    state: &Runtime,
    delivery: &mut Delivery,
    text: &str,
    target: Option<Target>,
    voice: Option<&str>,
    rate: u16,
) {
    if delivery
        .playback
        .play(text, target.map(|t| (t.id, t.revision)), voice, rate)
    {
        state.speaking.notify_one();
    }
}

fn cancel_audio(state: &Runtime) -> Result<()> {
    let mut delivery = state.delivery.lock().map_err(|_| Error::Storage)?;
    delivery.reply.cancel();
    delivery.playback.stop();
    Ok(())
}

#[tauri::command]
fn stop_audio(app: AppHandle, state: State<'_, Runtime>) -> Result<()> {
    cancel_audio(&state)?;
    emit(&app);
    Ok(())
}

#[tauri::command]
fn open_panel(app: AppHandle, state: State<'_, Runtime>) -> Result<()> {
    if state
        .delivery
        .lock()
        .map_err(|_| Error::Storage)?
        .active
        .is_none()
    {
        return Err(Error::InvalidInput);
    }
    platform::panel(&app, true).map_err(|_| Error::Unsupported)
}

#[tauri::command]
fn dismiss(app: AppHandle, window: WebviewWindow, state: State<'_, Runtime>) -> Result<()> {
    cancel_audio(&state)?;
    window.hide().map_err(|_| Error::Unsupported)?;
    emit(&app);
    Ok(())
}

#[tauri::command]
fn erase(app: AppHandle, state: State<'_, Runtime>, confirmation: String) -> Result<()> {
    if confirmation != "DELETE" {
        return Err(Error::InvalidInput);
    }
    let mut store = state.store.lock().map_err(|_| Error::Storage)?;
    store.clear()?;
    refresh_delivery(&app, &state, &store)?;
    cancel_audio(&state)?;
    state.changed.notify_one();
    emit(&app);
    Ok(())
}

#[tauri::command]
fn quit(app: AppHandle) {
    app.exit(0);
}

async fn schedule(app: AppHandle) {
    let rt = app.state::<Runtime>();
    loop {
        let ((claims, changed), wait) = match rt.store.lock() {
            Ok(mut store) => {
                let at = now();
                (
                    store.reconcile(at).unwrap_or_default(),
                    store.wait(at).unwrap_or(60),
                )
            }
            Err(_) => return,
        };
        if !claims.is_empty() {
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || present(&handle, &claims));
        } else {
            // Notify views of missed deadlines and expired pauses without idle redraws. The WebView owns display-only clocks.
            let resume = rt.store.lock().is_ok_and(|mut store| {
                store
                    .settings()
                    .is_ok_and(|s| s.paused_until.is_some_and(|p| p <= now()))
                    && store.configure(Setting::Pause(None), now()).is_ok()
            });
            if resume || changed {
                emit(&app);
            }
        }
        tokio::select! {
            _ = rt.changed.notified() => {},
            _ = tokio::time::sleep(Duration::from_secs(wait)) => {},
        }
    }
}

fn present(app: &AppHandle, claims: &[Reminder]) {
    let rt = app.state::<Runtime>();
    let Ok(store) = rt.store.lock() else {
        return;
    };
    let Ok(settings) = store.settings() else {
        return;
    };
    if !store.delivery_allowed(now()).unwrap_or(false) {
        return;
    }
    let Some(item) = claims.iter().find(|item| {
        store
            .get(item.id)
            .ok()
            .flatten()
            .is_some_and(|saved| saved.revision == item.revision)
    }) else {
        return;
    };
    let Ok(mut delivery) = rt.delivery.lock() else {
        return;
    };
    delivery.reply.reset();
    delivery.playback.stop();
    let target = Target::from(item);
    delivery.active = Some(target);
    if settings.speech && item.spoken {
        let title = if settings.discreet {
            "You have a reminder."
        } else {
            &item.title
        };
        play(
            &rt,
            &mut delivery,
            title,
            Some(target),
            settings.voice.as_deref(),
            settings.rate,
        );
    }
    drop(delivery);
    drop(store);
    let _ = platform::panel(app, false);
    emit(app);
}

async fn monitor_audio(app: AppHandle) {
    let rt = app.state::<Runtime>();
    loop {
        rt.speaking.notified().await;
        loop {
            let ((busy, update, owner), generation) = match rt.delivery.lock() {
                Ok(mut state) => (state.playback.poll(), state.playback.generation()),
                Err(_) => return,
            };
            if let Some((id, revision)) = owner {
                let handle = app.clone();
                let _ = app.run_on_main_thread(move || {
                    reply::automatic(&handle, Target { id, revision }, generation)
                });
            }
            if update {
                emit(&app);
            }
            if !busy {
                break;
            }
            tokio::time::sleep(Duration::from_millis(120)).await;
        }
    }
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let dir = app.path().app_local_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let store = Store::open(dir.join("brahm.sqlite"))
                .map_err(|_| std::io::Error::other("Could not open Brahm's database"))?;
            let tray = platform::tray(app.handle()).is_ok();
            app.manage(Runtime {
                store: Mutex::new(store),
                delivery: Mutex::default(),
                changed: Notify::new(),
                speaking: Notify::new(),
                tray,
            });
            let handle = app.handle().clone();
            reply::init(handle.clone());
            platform::main_window(&handle)?;
            tauri::async_runtime::spawn(schedule(handle.clone()));
            tauri::async_runtime::spawn(monitor_audio(handle));
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let rt = window.state::<Runtime>();
                if window.label() == "overlay" {
                    let _ = cancel_audio(&rt);
                    let _ = window.hide();
                    emit(window.app_handle());
                } else if rt.tray {
                    let _ = window.hide();
                } else {
                    let _ = window.minimize();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            snapshot,
            save,
            act,
            configure,
            voices,
            preview,
            stop_audio,
            open_panel,
            dismiss,
            quit,
            erase,
            reply::reply_start,
            reply::reply_finish,
            reply::reply_cancel,
            reply::reply_accept
        ])
        .build(tauri::generate_context!())
        .expect("initialize Brahm")
        .run(|app, event| match event {
            tauri::RunEvent::Exit => {
                let _ = cancel_audio(&app.state::<Runtime>());
            }
            #[cfg(target_os = "macos")]
            tauri::RunEvent::Reopen {
                has_visible_windows: false,
                ..
            } => {
                platform::show_main(app);
            }
            _ => {}
        });
}
