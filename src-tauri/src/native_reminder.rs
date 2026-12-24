//! Host side of the native (GPUI) break screen.
//!
//! The app re-runs its own executable with `--reminder`. The child gets one
//! JSON line of config on stdin, draws the break and reports back on stdout.
//! Everything that changes data (snoozes, streaks, tasks) stays in this
//! process. If the child cannot show the break, or dies during it, the caller's
//! fallback opens the webview screen instead.

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::Deserialize;

/// Config key in `appconfig.db`; the value `native` opts in.
pub const RENDERER_KEY: &str = "reminderRenderer";
pub const CHILD_FLAG: &str = "--reminder";

/// How long the child has to report that its windows are open.
const READY_TIMEOUT: Duration = Duration::from_secs(8);

/// One stdout line from the child. Mirrors `Event` in `reminder-gpui`.
#[derive(Debug, Deserialize)]
#[serde(tag = "event", rename_all = "camelCase")]
enum ChildEvent {
    Ready,
    Skipped,
    Finished,
    TaskDone { id: i64 },
}

/// What the host has to act on.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Skipped,
    Finished,
    TaskDone(i64),
    /// The child never showed the break, or exited without ending it.
    Failed,
}

/// Owns at most one child at a time.
#[derive(Default)]
pub struct Supervisor {
    active: Mutex<Option<(u64, Child)>>,
    next_id: AtomicU64,
}

impl Supervisor {
    fn lock(&self) -> MutexGuard<'_, Option<(u64, Child)>> {
        self.active.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// True while a native break is on screen (or starting).
    pub fn is_running(&self) -> bool {
        self.lock().is_some()
    }

    /// Removes the break from the screen without reporting an outcome.
    pub fn stop(&self) {
        if let Some((_, mut child)) = self.lock().take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    fn is_current(&self, id: u64) -> bool {
        self.lock().as_ref().is_some_and(|(current, _)| *current == id)
    }

    fn take(&self, id: u64) -> Option<Child> {
        let mut active = self.lock();
        if active.as_ref().is_some_and(|(current, _)| *current == id) {
            active.take().map(|(_, child)| child)
        } else {
            None
        }
    }

    /// Spawns `command`, sends it `config`, and calls `on_outcome` from a
    /// background thread. Nothing is reported for a child ended by `stop`.
    pub fn start(
        self: &Arc<Self>,
        mut command: Command,
        config: &str,
        ready_timeout: Duration,
        on_outcome: impl Fn(Outcome) + Send + 'static,
    ) -> Result<(), String> {
        self.stop();

        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|error| format!("Failed to start the native reminder: {error}"))?;

        // The pipe stays open (inside `child`) so the child can tell when the
        // host goes away.
        let written = match child.stdin.as_mut() {
            Some(stdin) => writeln!(stdin, "{config}").and_then(|()| stdin.flush()),
            None => Err(std::io::ErrorKind::BrokenPipe.into()),
        };
        let stdout = child.stdout.take();
        let (Ok(()), Some(stdout)) = (written, stdout) else {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Failed to talk to the native reminder".to_string());
        };

        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        *self.lock() = Some((id, child));

        let (sender, events) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if let Ok(event) = serde_json::from_str::<ChildEvent>(&line) {
                    if sender.send(event).is_err() {
                        break;
                    }
                }
            }
        });

        let supervisor = Arc::clone(self);
        std::thread::spawn(move || supervisor.watch(id, &events, ready_timeout, &on_outcome));

        Ok(())
    }

    fn watch(
        &self,
        id: u64,
        events: &mpsc::Receiver<ChildEvent>,
        ready_timeout: Duration,
        on_outcome: &dyn Fn(Outcome),
    ) {
        let mut ready = false;
        loop {
            let event = if ready {
                events.recv().ok()
            } else {
                events.recv_timeout(ready_timeout).ok()
            };
            let ending = match event {
                Some(ChildEvent::Ready) => {
                    ready = true;
                    continue;
                }
                Some(ChildEvent::TaskDone { id: task }) => {
                    on_outcome(Outcome::TaskDone(task));
                    continue;
                }
                Some(ChildEvent::Skipped) => Outcome::Skipped,
                Some(ChildEvent::Finished) => Outcome::Finished,
                None => Outcome::Failed,
            };

            // Already stopped or replaced: nothing to report.
            if !self.is_current(id) {
                return;
            }
            if ending == Outcome::Failed {
                // Stay "running" until the fallback is up, so the scheduler
                // does not mistake the gap for an abandoned break.
                on_outcome(ending);
                if let Some(mut child) = self.take(id) {
                    let _ = child.kill();
                    let _ = child.wait();
                }
            } else if let Some(mut child) = self.take(id) {
                // A child that ended its break exits by itself (after the chime).
                std::thread::spawn(move || {
                    let _ = child.wait();
                });
                on_outcome(ending);
            }
            return;
        }
    }
}

fn supervisor() -> &'static Arc<Supervisor> {
    static SUPERVISOR: std::sync::OnceLock<Arc<Supervisor>> = std::sync::OnceLock::new();
    SUPERVISOR.get_or_init(Arc::default)
}

/// True while a native break is on screen.
#[must_use]
pub fn is_running() -> bool {
    supervisor().is_running()
}

/// Closes the native break, if any, without recording anything.
pub fn stop() {
    supervisor().stop();
}

/// Scene name in `reminder-gpui` for a webview entry file, so both renderers
/// follow the one style table: `reminder-particles.html` → `particles`.
#[must_use]
pub fn scene_for_entry(entry: &str) -> &str {
    entry
        .strip_prefix("reminder-")
        .and_then(|name| name.strip_suffix(".html"))
        .unwrap_or("default")
}

/// The GPUI screen has no mirrored layout yet. Matches the `rtl: true` locales
/// in `src/i18n/config.ts`.
#[must_use]
pub fn is_right_to_left(language: &str) -> bool {
    matches!(
        language.split('-').next(),
        Some("ar" | "fa" | "he" | "ur")
    )
}

/// Runs the break screen if this process was started as the child.
pub fn run_child_if_requested() -> Option<i32> {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() != Some(CHILD_FLAG) {
        return None;
    }
    // `--windowed WxH` is only used by the smoke test.
    let windowed = match (args.next().as_deref(), args.next()) {
        (Some("--windowed"), Some(size)) => size
            .split_once('x')
            .and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))),
        _ => None,
    };
    match blink_eye_reminder::run_hosted(windowed) {
        Ok(()) => Some(0),
        Err(error) => {
            eprintln!("[NativeReminder] {error}");
            Some(1)
        }
    }
}

/// Starts this executable as the break screen.
pub fn start(config: &str, on_outcome: impl Fn(Outcome) + Send + 'static) -> Result<(), String> {
    let program = std::env::current_exe().map_err(|error| error.to_string())?;
    let mut command = Command::new(program);
    command.arg(CHILD_FLAG);
    supervisor().start(command, config, READY_TIMEOUT, on_outcome)
}

#[cfg(all(test, unix))]
mod tests {
    use super::{is_right_to_left, scene_for_entry, Outcome, Supervisor};
    use std::process::Command;
    use std::sync::{mpsc, Arc};
    use std::time::Duration;

    const WAIT: Duration = Duration::from_secs(5);

    fn run(script: &str, ready_timeout: Duration) -> (Arc<Supervisor>, mpsc::Receiver<Outcome>) {
        let supervisor = Arc::new(Supervisor::default());
        let (sender, outcomes) = mpsc::channel();
        let mut command = Command::new("/bin/sh");
        command.args(["-c", script]);
        supervisor
            .start(command, "{}", ready_timeout, move |outcome| {
                let _ = sender.send(outcome);
            })
            .expect("start fake child");
        (supervisor, outcomes)
    }

    fn all(outcomes: &mpsc::Receiver<Outcome>) -> Vec<Outcome> {
        let mut seen = Vec::new();
        while let Ok(outcome) = outcomes.recv_timeout(WAIT) {
            seen.push(outcome);
        }
        seen
    }

    const READY: &str = r#"read config; echo '{"event":"ready"}';"#;

    #[test]
    fn reports_a_finished_break_once() {
        let script = format!(r#"{READY} echo noise; echo '{{"event":"finished"}}'"#);
        let (supervisor, outcomes) = run(&script, WAIT);
        assert_eq!(all(&outcomes), [Outcome::Finished]);
        assert!(!supervisor.is_running());
    }

    #[test]
    fn reports_tasks_then_skip() {
        let script = format!(
            r#"{READY} echo '{{"event":"taskDone","id":7}}'; echo '{{"event":"skipped"}}'"#
        );
        let (_supervisor, outcomes) = run(&script, WAIT);
        assert_eq!(all(&outcomes), [Outcome::TaskDone(7), Outcome::Skipped]);
    }

    #[test]
    fn crash_before_the_windows_open_falls_back() {
        let (_supervisor, outcomes) = run("exit 1", WAIT);
        assert_eq!(all(&outcomes), [Outcome::Failed]);
    }

    #[test]
    fn crash_during_the_break_falls_back() {
        let (_supervisor, outcomes) = run(&format!("{READY} exit 1"), WAIT);
        assert_eq!(all(&outcomes), [Outcome::Failed]);
    }

    #[test]
    fn hung_child_is_killed_and_falls_back() {
        let (supervisor, outcomes) = run("exec sleep 30", Duration::from_millis(200));
        assert_eq!(all(&outcomes), [Outcome::Failed]);
        assert!(!supervisor.is_running());
    }

    #[test]
    fn still_running_while_the_fallback_opens() {
        let supervisor = Arc::new(Supervisor::default());
        let (sender, seen) = mpsc::channel();
        let watched = Arc::clone(&supervisor);
        let mut command = Command::new("/bin/sh");
        command.args(["-c", "exit 1"]);
        supervisor
            .start(command, "{}", WAIT, move |_| {
                let _ = sender.send(watched.is_running());
            })
            .expect("start fake child");
        assert_eq!(seen.recv_timeout(WAIT), Ok(true));
    }

    #[test]
    fn stopping_reports_nothing() {
        let script = format!("{READY} exec sleep 30");
        let (supervisor, outcomes) = run(&script, WAIT);
        assert!(supervisor.is_running());
        supervisor.stop();
        assert!(!supervisor.is_running());
        assert_eq!(all(&outcomes), []);
    }

    #[test]
    fn right_to_left_languages_are_recognised() {
        for code in ["ar", "fa", "he", "ur", "ar-EG"] {
            assert!(is_right_to_left(code), "{code}");
        }
        for code in ["en", "bn", "hi", "es-ES"] {
            assert!(!is_right_to_left(code), "{code}");
        }
    }

    #[test]
    fn entry_files_map_to_scene_names() {
        assert_eq!(scene_for_entry("reminder-particles.html"), "particles");
        assert_eq!(scene_for_entry("reminder-default.html"), "default");
    }
}
