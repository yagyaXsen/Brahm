mod scheduling;
mod store;
pub mod voice;

pub use store::Store;

use serde::{Deserialize, Serialize};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Error {
    InvalidInput,
    StaleRevision,
    Storage,
    Unsupported,
}

impl From<rusqlite::Error> for Error {
    fn from(_: rusqlite::Error) -> Self {
        Self::Storage
    }
}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, Serialize)]
pub struct Reminder {
    pub id: i64,
    pub revision: i64,
    pub series: i64,
    pub closed_at: Option<i64>,
    pub title: String,
    pub notes: String,
    pub due: i64,
    pub next_at: Option<i64>,
    pub repeat: u8,
    pub state: String,
    pub retries: u8,
    pub follow_up: bool,
    pub spoken: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    pub title: String,
    pub notes: String,
    pub due: i64,
    pub repeat: u8,
    pub spoken: bool,
    pub follow_up: bool,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum VoiceMode {
    #[default]
    OutputOnly,
    PushToTalk,
    Conversation,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Serialize)]
pub struct Settings {
    pub theme: Theme,
    pub mode: VoiceMode,
    pub rate: u16,
    pub voice: Option<String>,
    pub speech: bool,
    pub discreet: bool,
    pub collapsed: bool,
    pub reduced_motion: bool,
    pub compact: bool,
    pub paused_until: Option<i64>,
    pub quiet_start: u16,
    pub quiet_end: u16,
    pub quiet_days: u8,
    pub onboarded: bool,
    pub snooze: u16,
    pub follow_up: bool,
}

#[derive(Deserialize)]
#[serde(tag = "key", content = "value", rename_all = "snake_case")]
pub enum Setting {
    Theme(Theme),
    Mode(VoiceMode),
    Rate(u16),
    Voice(Option<String>),
    Speech(bool),
    Discreet(bool),
    Collapsed(bool),
    ReducedMotion(bool),
    Compact(bool),
    Pause(Option<i64>),
    QuietStart(u16),
    QuietEnd(u16),
    QuietDays(u8),
    Onboarded(bool),
    Snooze(u16),
    FollowUp(bool),
}

#[derive(Debug, Copy, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    Complete,
    Skip,
    Acknowledge,
    Undo,
    Delete { series: bool },
    Snooze { minutes: u16 },
    Reschedule { due: i64 },
}

#[derive(Serialize)]
pub struct Activity {
    pub id: i64,
    pub at: i64,
    pub kind: String,
    pub title: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SpeechStatus {
    Idle,
    Speaking,
}

#[derive(Serialize)]
pub struct Voice {
    pub id: String,
    pub language: String,
}

pub struct Utterance<'a> {
    pub text: &'a str,
    pub voice: Option<&'a str>,
    pub rate: f32,
    pub volume: f32,
}

pub trait SpeechService {
    type Error;
    fn voices(&self) -> std::result::Result<Vec<Voice>, Self::Error>;
    fn speak(&mut self, utterance: Utterance<'_>) -> std::result::Result<(), Self::Error>;
    fn cancel(&mut self) -> std::result::Result<(), Self::Error>;
    fn status(&self) -> SpeechStatus;
}
