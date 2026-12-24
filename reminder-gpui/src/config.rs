//! Launch configuration and the events sent back to the host process.
//!
//! The field names match the `?config=` JSON that `reminder_scheduler.rs`
//! already puts on the webview URL, plus what the webview used to fetch with
//! `invoke` (theme, language, today's tasks, snooze allowance).

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub background_style: String,
    pub reminder_text: String,
    pub is_premium: bool,
    pub is_strict_mode: bool,
    pub can_snooze: bool,
    pub timer_style: String,
    pub duration_secs: i64,
    pub screen_time_hours: u32,
    pub screen_time_minutes: u32,
    pub is_update_available: bool,
    pub language: String,
    pub theme: String,
    pub tasks: Vec<Task>,
    pub sound_path: Option<String>,
    /// Cover every monitor, or only the primary one.
    pub all_displays: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Task {
    pub id: i64,
    pub title: String,
    #[serde(default)]
    pub reminder_time: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            background_style: "default".into(),
            reminder_text: String::new(),
            is_premium: false,
            is_strict_mode: false,
            can_snooze: true,
            timer_style: "circle".into(),
            duration_secs: 20,
            screen_time_hours: 0,
            screen_time_minutes: 0,
            is_update_available: false,
            language: "en".into(),
            theme: "dark".into(),
            tasks: Vec::new(),
            sound_path: None,
            all_displays: true,
        }
    }
}

/// One JSON object per stdout line; the host applies it to its database.
#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "event", rename_all = "camelCase")]
pub enum Event {
    /// The windows are open; until this arrives the host may fall back.
    Ready,
    /// The user skipped the break (`skip_reminder { snoozed: true }`).
    Skipped,
    /// The countdown ran out (`skip_reminder { snoozed: false }`).
    Finished,
    TaskDone {
        id: i64,
    },
}

pub fn emit(event: Event) {
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    if let Ok(line) = serde_json::to_string(&event) {
        let _ = writeln!(out, "{line}");
        let _ = out.flush();
    }
}
