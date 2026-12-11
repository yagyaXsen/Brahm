use crate::{emit, now, play, Error, Result, Runtime, Target, HAS_SPEECH};
use brahm_reminders::VoiceMode;
use serde::Serialize;
use tauri::{AppHandle, Manager, State};

#[derive(Clone, Copy, Default, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum VoiceState {
    #[default]
    Idle,
    Speaking,
    Listening,
    Transcribing,
    Validating,
    Saving,
    Processing,
    Clarification,
    Confirmed,
    Error,
    Timeout,
    Muted,
    PermissionDenied,
    RecognitionUnavailable,
}

#[derive(Default)]
pub struct Reply {
    generation: u64,
    session: Option<(u64, Target)>,
    state: VoiceState,
    review: Option<(Target, brahm_reminders::Action, &'static str)>,
}

impl Reply {
    pub fn busy(&self) -> bool {
        self.session.is_some()
    }
    pub fn visible_state(&self, playback: &crate::speech::Playback) -> VoiceState {
        if playback.is_active() && matches!(self.state, VoiceState::Idle) {
            VoiceState::Speaking
        } else {
            self.state
        }
    }
    pub fn review_label(&self) -> Option<String> {
        self.review.map(|(_, action, label)| match action {
            brahm_reminders::Action::Snooze { minutes } => format!("Snooze for {minutes} minutes"),
            brahm_reminders::Action::Reschedule { due } => {
                let minutes = (due.saturating_sub(now()).max(0) as u64).div_ceil(60);
                format!("Reschedule for about {minutes} minutes from now")
            }
            _ => label.trim_end_matches('.').to_owned(),
        })
    }
    pub fn reset(&mut self) {
        self.cancel();
        self.state = VoiceState::Idle;
    }
    pub fn cancel(&mut self) {
        if let Some((token, _)) = self.session.take() {
            native::cancel(token);
            self.state = VoiceState::Idle;
        }
        if self.review.take().is_some() {
            self.state = VoiceState::Idle;
        }
    }
}

fn start(app: &AppHandle, target: Target, automatic: Option<u64>) -> Result<()> {
    if !HAS_SPEECH {
        return Err(Error::Unsupported);
    }
    let rt = app.state::<Runtime>();
    let store = rt.store.lock().map_err(|_| Error::Storage)?;
    let settings = store.settings()?;
    let mut delivery = rt.delivery.lock().map_err(|_| Error::Storage)?;
    if delivery.active != Some(target)
        || store
            .get(target.id)?
            .is_none_or(|r| r.revision != target.revision)
    {
        return Err(Error::StaleRevision);
    }
    if delivery.reply.busy() || settings.mode == VoiceMode::OutputOnly {
        return Err(Error::InvalidInput);
    }
    if let Some(generation) = automatic {
        if !store.delivery_allowed(now())?
            || settings.mode != VoiceMode::Conversation
            || delivery.playback.generation() != generation
            || delivery.playback.is_active()
            || !app
                .get_webview_window("overlay")
                .is_some_and(|w| w.is_visible().unwrap_or(false))
        {
            return Err(Error::InvalidInput);
        }
    } else {
        delivery.playback.stop();
        if delivery.playback.is_active() {
            return Err(Error::Unsupported);
        }
    }
    delivery.reply.reset();
    let token = delivery
        .reply
        .generation
        .checked_add(1)
        .ok_or(Error::Unsupported)?;
    delivery.reply.generation = token;
    delivery.reply.session = Some((token, target));
    delivery.reply.state = VoiceState::Processing;
    native::begin(token, automatic.is_none());
    emit(app);
    Ok(())
}

pub fn automatic(app: &AppHandle, target: Target, generation: u64) {
    let _ = start(app, target, Some(generation));
}

#[tauri::command]
pub fn reply_start(app: AppHandle, target: Target) -> Result<()> {
    start(&app, target, None)
}

#[tauri::command]
pub fn reply_cancel(app: AppHandle, rt: State<'_, Runtime>, target: Target) -> Result<()> {
    let mut d = rt.delivery.lock().map_err(|_| Error::Storage)?;
    if d.active == Some(target) {
        d.reply.cancel();
    }
    emit(&app);
    Ok(())
}

#[tauri::command]
pub fn reply_finish(app: AppHandle, rt: State<'_, Runtime>, target: Target) -> Result<()> {
    let token = {
        let mut d = rt.delivery.lock().map_err(|_| Error::Storage)?;
        let Some((token, _)) = d.reply.session.filter(|(_, t)| *t == target) else {
            return Ok(());
        };
        if !matches!(d.reply.state, VoiceState::Listening) {
            if matches!(d.reply.state, VoiceState::Processing) {
                d.reply.cancel();
            }
            emit(&app);
            return Ok(());
        }
        token
    };
    native::submit(token);
    Ok(())
}

#[tauri::command]
pub fn reply_accept(app: AppHandle, rt: State<'_, Runtime>, target: Target) -> Result<()> {
    let (action, label) = {
        let d = rt.delivery.lock().map_err(|_| Error::Storage)?;
        let Some((_, action, label)) = d.reply.review.filter(|(t, _, _)| *t == target) else {
            return Err(Error::StaleRevision);
        };
        (action, label)
    };
    commit(&app, target, action, label)
}

fn commit(
    app: &AppHandle,
    target: Target,
    action: brahm_reminders::Action,
    label: &str,
) -> Result<()> {
    let rt = app.state::<Runtime>();
    let mut store = rt.store.lock().map_err(|_| Error::Storage)?;
    let mut d = rt.delivery.lock().map_err(|_| Error::Storage)?;
    if d.active != Some(target) {
        return Err(Error::StaleRevision);
    }
    d.reply.state = VoiceState::Saving;
    store.act(target.id, target.revision, action, now())?;
    d.reply.review = None;
    d.reply.state = VoiceState::Confirmed;
    d.active = None;
    let settings = store.settings()?;
    let confirmation = match action {
        brahm_reminders::Action::Snooze { minutes } => {
            format!("I'll remind you in {minutes} minutes.")
        }
        brahm_reminders::Action::Reschedule { .. } => "Reminder rescheduled.".into(),
        _ => label.into(),
    };
    if settings.speech {
        play(
            &rt,
            &mut d,
            &confirmation,
            None,
            settings.voice.as_deref(),
            settings.rate,
        );
    }
    rt.changed.notify_one();
    emit(app);
    Ok(())
}

#[cfg(target_os = "macos")]
fn event(app: &AppHandle, token: u64, kind: i32, text: Option<&str>) {
    use brahm_reminders::{
        voice::{parse, Intent},
        Action,
    };
    let rt = app.state::<Runtime>();
    let mut d = match rt.delivery.lock() {
        Ok(d) => d,
        Err(_) => return,
    };
    let Some((_, target)) = d.reply.session.filter(|(current, _)| *current == token) else {
        return;
    };
    if !matches!(kind, 1 | 2) {
        d.reply.session = None;
    }
    d.reply.state = match kind {
        1 => VoiceState::Listening,
        2 => VoiceState::Transcribing,
        3 | 8 => VoiceState::Validating,
        4 => VoiceState::PermissionDenied,
        5 => VoiceState::RecognitionUnavailable,
        6 => VoiceState::Timeout,
        _ => VoiceState::Error,
    };
    if matches!(kind, 3 | 8) {
        let intent = text.map_or(Intent::Unknown, parse);
        let pair = match intent {
            Intent::Snooze(minutes) => Some((Action::Snooze { minutes }, "Snooze reminder")),
            Intent::Reschedule(minutes) => Some((
                Action::Reschedule {
                    due: now() + i64::from(minutes) * 60,
                },
                "Reschedule reminder",
            )),
            Intent::Complete | Intent::Start => Some((Action::Complete, "Marked done.")),
            Intent::Acknowledge => Some((Action::Acknowledge, "Acknowledged.")),
            Intent::Skip => Some((Action::Skip, "Skip this occurrence")),
            _ => None,
        };
        if let Some((action, label)) = pair {
            if kind == 8 || matches!(action, Action::Skip) {
                d.reply.review = Some((target, action, label));
                d.reply.state = VoiceState::Clarification;
            } else {
                drop(d);
                if commit(app, target, action, label).is_err() {
                    if let Ok(mut d) = rt.delivery.lock() {
                        d.reply.state = VoiceState::Error;
                    }
                    emit(app);
                }
                return;
            }
        } else {
            d.reply.state = if matches!(intent, Intent::Cancel) {
                VoiceState::Idle
            } else {
                VoiceState::Clarification
            };
        }
    }
    emit(app);
}

pub fn init(app: AppHandle) {
    native::init(app);
}

#[cfg(target_os = "macos")]
mod native {
    use std::{
        ffi::{c_char, CStr},
        sync::OnceLock,
    };
    use tauri::AppHandle;

    static APP: OnceLock<AppHandle> = OnceLock::new();
    pub fn init(app: AppHandle) {
        let _ = APP.set(app);
    }
    extern "C" {
        fn brahm_voice_begin(
            token: u64,
            ask: bool,
            hindi: bool,
            callback: extern "C" fn(u64, i32, *const c_char),
        );
        fn brahm_voice_submit(token: u64);
        fn brahm_voice_cancel(token: u64);
    }
    extern "C" fn callback(token: u64, kind: i32, text: *const c_char) {
        if let Some(app) = APP.get() {
            // The native adapter keeps the buffer alive during this callback.
            let text = if text.is_null() {
                None
            } else {
                unsafe { CStr::from_ptr(text) }.to_str().ok()
            };
            super::event(app, token, kind, text);
        }
    }
    pub fn begin(token: u64, ask: bool) {
        unsafe {
            brahm_voice_begin(token, ask, false, callback);
        }
    }
    pub fn submit(token: u64) {
        unsafe {
            brahm_voice_submit(token);
        }
    }
    pub fn cancel(token: u64) {
        unsafe {
            brahm_voice_cancel(token);
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod native {
    pub fn init(_: tauri::AppHandle) {}
    pub fn begin(_: u64, _: bool) {}
    pub fn submit(_: u64) {}
    pub fn cancel(_: u64) {}
}
