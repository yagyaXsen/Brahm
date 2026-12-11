use crate::{changed, play, Error, Result, Runtime};
#[cfg(any(target_os = "macos", test))]
use brahm_feasibility_core::voice::parse;
use brahm_feasibility_core::voice::Intent;
use serde::{Deserialize, Serialize};
use std::sync::atomic::Ordering;
use tauri::{AppHandle, Manager, State, WebviewWindow};

#[derive(Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Mode {
    #[default]
    OutputOnly,
    PushToTalk,
    Conversation,
}

#[derive(Clone, Copy)]
struct Session {
    token: u64,
    reminder: (i64, i64),
}

pub(crate) struct VoiceInput {
    mode: Mode,
    hindi: bool,
    token: u64,
    session: Option<Session>,
    status: &'static str,
    listening: bool,
    confirm_skip: Option<(i64, i64)>,
    review: Option<(Intent, (i64, i64))>,
}

impl Default for VoiceInput {
    fn default() -> Self {
        Self {
            mode: Mode::OutputOnly,
            hindi: false,
            token: 0,
            session: None,
            status: "Voice input off",
            listening: false,
            confirm_skip: None,
            review: None,
        }
    }
}

#[derive(Serialize)]
pub(crate) struct VoiceSnapshot {
    mode: Mode,
    supported: bool,
    hindi: bool,
    busy: bool,
    listening: bool,
    status: &'static str,
    confirm_skip: bool,
    review: Option<String>,
}

impl VoiceInput {
    pub(crate) fn snapshot(&self) -> VoiceSnapshot {
        VoiceSnapshot {
            mode: self.mode,
            supported: cfg!(target_os = "macos"),
            hindi: self.hindi,
            busy: self.session.is_some(),
            listening: self.listening,
            status: self.status,
            confirm_skip: self.confirm_skip.is_some(),
            review: self.review.as_ref().map(|(intent, _)| match intent {
                Intent::Snooze(minutes) => format!("Confirm snooze for {minutes} minutes"),
                Intent::Reschedule(minutes) => format!("Confirm new time in {minutes} minutes"),
                Intent::Complete => "Confirm completion".into(),
                Intent::Acknowledge => "Confirm acknowledgement".into(),
                Intent::Start => "Confirm start".into(),
                Intent::Skip => "Confirm skip".into(),
                _ => unreachable!("review contains an actionable intent"),
            }),
        }
    }

    #[cfg(any(target_os = "macos", test))]
    fn take_session(&mut self, token: u64) -> Option<Session> {
        let session = self.session.filter(|session| session.token == token)?;
        self.session = None;
        self.listening = false;
        Some(session)
    }

    pub(crate) fn cancel(&mut self) {
        if self.session.is_some() || self.confirm_skip.is_some() || self.review.is_some() {
            self.status = "Voice reply cancelled";
        }
        if let Some(session) = self.session.take() {
            native::cancel(session.token);
        }
        self.listening = false;
        self.confirm_skip = None;
        self.review = None;
    }

    pub(crate) fn new_reminder(&mut self) {
        self.cancel();
        self.status = if self.mode == Mode::OutputOnly {
            "Voice input off"
        } else {
            "Voice reply available"
        };
    }
}

#[tauri::command]
pub(crate) fn voice_configure(
    app: AppHandle,
    runtime: State<'_, Runtime>,
    mode: Mode,
    hindi: bool,
) -> Result<()> {
    if !cfg!(target_os = "macos") && mode != Mode::OutputOnly {
        return Err(Error::InvalidInput);
    }
    let mut voice = runtime.voice.lock().map_err(|_| Error::Storage)?;
    voice.mode = mode;
    voice.hindi = hindi;
    voice.new_reminder();
    changed(&app);
    Ok(())
}

fn begin(app: &AppHandle, reminder: (i64, i64), automatic: bool) -> Result<()> {
    let runtime = app.state::<Runtime>();
    let active = *runtime.active.lock().map_err(|_| Error::Storage)?;
    if active != Some(reminder) || runtime.paused.load(Ordering::Relaxed) {
        return Err(Error::StaleRevision);
    }
    let store = runtime.store.lock().map_err(|_| Error::Storage)?;
    if store.awaiting(reminder.0, reminder.1)?.is_none() {
        return Err(Error::StaleRevision);
    }
    let mut voice = runtime.voice.lock().map_err(|_| Error::Storage)?;
    if !cfg!(target_os = "macos")
        || voice.mode == Mode::OutputOnly
        || (automatic && voice.mode != Mode::Conversation)
        || voice.session.is_some()
        || (automatic && voice.confirm_skip.is_some())
    {
        return Err(Error::InvalidInput);
    }
    let mut playback = runtime.playback.lock().map_err(|_| Error::Storage)?;
    if playback.is_active() {
        if automatic {
            return Err(Error::InvalidInput);
        }
        playback.stop();
        if playback.is_active() {
            return Err(Error::InvalidInput);
        }
    }
    voice.confirm_skip = None;
    voice.review = None;
    voice.token = voice.token.checked_add(1).ok_or(Error::InvalidInput)?;
    let token = voice.token;
    voice.session = Some(Session { token, reminder });
    voice.status = "Preparing on-device speech recognition";
    native::begin(token, !automatic, voice.hindi);
    changed(app);
    Ok(())
}

pub(crate) fn after_playback(app: &AppHandle, reminder: (i64, i64)) {
    if app
        .get_webview_window("overlay")
        .is_some_and(|window| window.is_visible().unwrap_or(false))
    {
        let _ = begin(app, reminder, true);
    }
}

#[tauri::command]
pub(crate) fn voice_start(app: AppHandle, id: i64, revision: i64) -> Result<()> {
    begin(&app, (id, revision), false)
}

#[tauri::command]
pub(crate) fn voice_submit(
    app: AppHandle,
    runtime: State<'_, Runtime>,
    id: i64,
    revision: i64,
) -> Result<()> {
    let token = {
        let mut voice = runtime.voice.lock().map_err(|_| Error::Storage)?;
        let Some(session) = voice
            .session
            .filter(|session| session.reminder == (id, revision))
        else {
            return Ok(());
        };
        if voice.listening {
            Some(session.token)
        } else {
            voice.cancel();
            None
        }
    };
    if let Some(token) = token {
        native::submit(token);
    } else {
        changed(&app);
    }
    Ok(())
}

#[tauri::command]
pub(crate) fn voice_cancel(
    app: AppHandle,
    runtime: State<'_, Runtime>,
    id: i64,
    revision: i64,
) -> Result<()> {
    let active = runtime.active.lock().map_err(|_| Error::Storage)?;
    if *active == Some((id, revision)) {
        cancel(&app, &runtime)?;
    }
    Ok(())
}

pub(crate) fn cancel(app: &AppHandle, runtime: &Runtime) -> Result<()> {
    runtime.voice.lock().map_err(|_| Error::Storage)?.cancel();
    changed(app);
    Ok(())
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(crate) enum VisualAction {
    Snooze { minutes: u16 },
    Reschedule { minutes: u16 },
    Acknowledge,
    Start,
    Skip,
    ConfirmVoice,
}

#[tauri::command]
pub(crate) fn voice_action(
    app: AppHandle,
    window: WebviewWindow,
    id: i64,
    revision: i64,
    action: VisualAction,
) -> Result<()> {
    if window.label() != "overlay" {
        return Err(Error::InvalidInput);
    }
    let intent = match action {
        VisualAction::Snooze { minutes } => Intent::Snooze(minutes),
        VisualAction::Reschedule { minutes } => Intent::Reschedule(minutes),
        VisualAction::Acknowledge => Intent::Acknowledge,
        VisualAction::Start => Intent::Start,
        VisualAction::Skip => Intent::Skip,
        VisualAction::ConfirmVoice => {
            let runtime = app.state::<Runtime>();
            let (intent, reminder) = {
                let mut voice = runtime.voice.lock().map_err(|_| Error::Storage)?;
                if voice.review.as_ref().map(|(_, reminder)| *reminder) != Some((id, revision)) {
                    return Err(Error::StaleRevision);
                }
                voice.review.take().ok_or(Error::InvalidInput)?
            };
            let speak = !matches!(intent, Intent::Skip);
            return apply(&app, reminder, intent, speak);
        }
    };
    apply(&app, (id, revision), intent, false)
}

fn apply(app: &AppHandle, reminder: (i64, i64), intent: Intent, spoken: bool) -> Result<()> {
    let runtime = app.state::<Runtime>();
    let mut active = runtime.active.lock().map_err(|_| Error::Storage)?;
    let (id, revision) = reminder;
    if *active != Some(reminder) {
        return Err(Error::StaleRevision);
    }
    let mut store = runtime.store.lock().map_err(|_| Error::Storage)?;
    if store.awaiting(id, revision)?.is_none() {
        return Err(Error::StaleRevision);
    }
    let mut voice = runtime.voice.lock().map_err(|_| Error::Storage)?;
    voice.cancel();
    let (status, confirmation) = match intent {
        Intent::Snooze(minutes) | Intent::Reschedule(minutes) => {
            let snooze = matches!(intent, Intent::Snooze(_));
            store.postpone(id, revision, minutes)?;
            if snooze {
                (
                    "Snooze saved",
                    format!("I'll remind you in {minutes} minutes."),
                )
            } else {
                (
                    "New reminder time saved",
                    format!("Reminder moved to {minutes} minutes from now."),
                )
            }
        }
        Intent::Complete | Intent::Start => {
            store.complete(id, revision)?;
            ("Completion saved", "Marked done.".into())
        }
        Intent::Acknowledge => {
            store.acknowledge(id, revision)?;
            (
                "Acknowledgement saved",
                "Acknowledged. Follow-ups stopped.".into(),
            )
        }
        Intent::Skip if !spoken => {
            store.skip(id, revision)?;
            ("Skip saved", "Skipped this reminder.".into())
        }
        other => {
            voice.status = match other {
                Intent::Skip => {
                    voice.confirm_skip = Some(reminder);
                    "Skip this reminder? Confirm with the button."
                }
                Intent::Cancel => "Voice reply cancelled",
                Intent::Clarify => "Use an unambiguous delay from 1 minute to 24 hours",
                _ => "Command not understood. Use the reminder buttons.",
            };
            changed(app);
            return Ok(());
        }
    };
    *active = None;
    voice.status = status;
    runtime.change.notify_one();
    if spoken {
        play(&runtime, &confirmation, None);
    } else if let Ok(mut playback) = runtime.playback.lock() {
        playback.stop_owner(reminder);
    }
    changed(app);
    Ok(())
}

#[cfg(any(target_os = "macos", test))]
impl VoiceInput {
    fn capture_event(
        &mut self,
        token: u64,
        event: i32,
        transcript: Option<&str>,
    ) -> Option<Session> {
        if !self.session.is_some_and(|session| session.token == token) {
            return None;
        }
        match event {
            1 => {
                self.listening = true;
                self.status = "Listening";
                return None;
            }
            2 => {
                self.listening = false;
                self.status = "Transcribing on this device";
                return None;
            }
            _ => {}
        }
        let session = self.take_session(token)?;
        self.status = match event {
            3 => "Checking voice reply",
            4 => "Microphone or speech recognition permission is unavailable",
            5 => "Offline speech recognition is unavailable for this device or locale",
            6 => "No usable reply heard before timeout",
            8 => {
                let intent = transcript.map_or(Intent::Unknown, parse);
                if matches!(
                    intent,
                    Intent::Snooze(_)
                        | Intent::Reschedule(_)
                        | Intent::Complete
                        | Intent::Acknowledge
                        | Intent::Start
                        | Intent::Skip
                ) {
                    self.review = Some((intent, session.reminder));
                    "Speech confidence was low. Review the proposed action."
                } else {
                    "Speech confidence was low. Use the reminder buttons."
                }
            }
            _ => "Speech recognition failed or confidence was too low",
        };
        (event == 3).then_some(session)
    }
}

#[cfg(target_os = "macos")]
fn on_event(app: &AppHandle, token: u64, event: i32, transcript: Option<&str>) {
    let runtime = app.state::<Runtime>();
    let session = match runtime.voice.lock() {
        Ok(mut voice) => voice.capture_event(token, event, transcript),
        Err(_) => return,
    };
    if let Some(session) = session {
        let result = apply(
            app,
            session.reminder,
            transcript.map_or(Intent::Unknown, parse),
            true,
        );
        if let Err(error) = result {
            if let Ok(mut voice) = runtime.voice.lock() {
                voice.status = match error {
                    Error::StaleRevision => "The reminder changed before the reply was saved",
                    _ => "Could not save the voice action",
                };
            }
        }
    }
    changed(app);
}

#[cfg(target_os = "macos")]
pub(crate) mod native {
    use std::{
        ffi::{c_char, CStr},
        sync::OnceLock,
    };
    use tauri::AppHandle;

    static APP: OnceLock<AppHandle> = OnceLock::new();
    pub(crate) fn init(app: AppHandle) {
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

    extern "C" fn event(token: u64, kind: i32, transcript: *const c_char) {
        let text = if transcript.is_null() {
            None
        } else {
            // The native callback owns the UTF-8 buffer for this invocation.
            unsafe { CStr::from_ptr(transcript) }.to_str().ok()
        };
        if let Some(app) = APP.get() {
            super::on_event(app, token, kind, text);
        }
    }

    pub(super) fn begin(token: u64, ask: bool, hindi: bool) {
        unsafe { brahm_voice_begin(token, ask, hindi, event) }
    }
    pub(super) fn submit(token: u64) {
        // The native implementation may emit a processing event synchronously.
        unsafe { brahm_voice_submit(token) }
    }
    pub(super) fn cancel(token: u64) {
        unsafe { brahm_voice_cancel(token) }
    }
}

#[cfg(not(target_os = "macos"))]
mod native {
    pub(super) fn begin(_: u64, _: bool, _: bool) {}
    pub(super) fn submit(_: u64) {}
    pub(super) fn cancel(_: u64) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(token: u64) -> VoiceInput {
        VoiceInput {
            mode: Mode::PushToTalk,
            session: Some(Session {
                token,
                reminder: (42, 3),
            }),
            ..VoiceInput::default()
        }
    }

    #[test]
    fn mic_state_and_terminal_results_are_bound_to_the_current_token() {
        let mut input = session(17);
        assert!(input.capture_event(16, 1, None).is_none());
        assert!(!input.listening);
        input.capture_event(17, 1, None);
        assert!(input.listening);
        input.capture_event(17, 2, None);
        assert!(!input.listening);
        let result = input.capture_event(17, 3, Some("done")).unwrap();
        assert_eq!(result.reminder, (42, 3));
        assert!(input.capture_event(17, 3, Some("done")).is_none());
    }

    #[test]
    fn terminal_failures_and_cancel_disable_capture_without_proposing_a_write() {
        for code in [4, 5, 6, 7] {
            let mut input = session(17);
            input.capture_event(17, 1, None);
            assert!(input.capture_event(17, code, None).is_none());
            assert!(!input.listening && input.session.is_none() && input.review.is_none());
        }
        let mut input = session(17);
        input.cancel();
        assert!(input.capture_event(17, 3, Some("done")).is_none());
        let mut input = session(18);
        assert!(input
            .capture_event(18, 8, Some("remind me after thirty minutes"))
            .is_none());
        assert!(matches!(input.review, Some((Intent::Snooze(30), (42, 3)))));
    }
}
