//! Lock the device screen (workstation lock) on macOS, Windows and Linux.
//!
//! Invoked from the break overlay's lock button (see
//! `docs/lock-screen.md`). Deliberately implemented with only
//! `std::process::Command` — spawning each OS's own lock tool — so no
//! platform crates or permissions manifests are needed:
//!
//! - **Windows:** `rundll32 user32.dll,LockWorkStation`, the classic
//!   user32 entry point.
//! - **macOS:** first the official lock shortcut (Ctrl+Cmd+Q) via
//!   System Events; if that is unavailable (it needs an Accessibility
//!   grant), fall back to the `loginwindow` lock Apple event
//!   (`aevtrlqo`) that long-standing lock utilities use.
//! - **Linux:** a fallback chain across session managers — logind
//!   (`loginctl lock-session`, optionally scoped to `$XDG_SESSION_ID`),
//!   then GNOME/freedesktop ScreenSaver over D-Bus (qdbus/dbus-send),
//!   then `xdg-screensaver`, then `xscreensaver-command`. The first
//!   tool that exits successfully wins; desktops differ, hence the chain.
//!
//! No locking attempt is made at import/startup time; this runs only when
//! the user confirms the lock action from the break screen.

use std::process::Command;

/// Run a command, mapping a non-zero exit (or spawn failure) to an error
/// carrying its stderr for diagnosis.
fn run(command: &mut Command) -> Result<(), String> {
    let output = command
        .output()
        .map_err(|e| format!("{}: {e}", command_program(command)))?;
    if output.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stderr = stderr.trim();
        Err(if stderr.is_empty() {
            format!(
                "{} exited with {}",
                command_program(command),
                output.status
            )
        } else {
            format!("{}: {stderr}", command_program(command))
        })
    }
}

fn command_program(command: &Command) -> String {
    command
        .get_program()
        .to_string_lossy()
        .into_owned()
}

#[cfg(target_os = "windows")]
fn lock_impl() -> Result<(), String> {
    let mut command = Command::new("rundll32.exe");
    command.arg("user32.dll,LockWorkStation");
    run(&mut command)
}

#[cfg(target_os = "macos")]
fn lock_impl() -> Result<(), String> {
    // 1) The official lock shortcut (Ctrl+Cmd+Q, macOS 10.13+) sent via
    //    System Events. Requires Accessibility permission for this app;
    //    without it osascript fails, and we fall through to the fallback.
    // 2) The `loginwindow` lock event (`aevtrlqo`) — the trick lock
    //    utilities have used for years, no keystroke synthesis involved.
    let scripts = [
        "tell application \"System Events\" to keystroke \"q\" \
         using {control down, command down}",
        "tell application \"loginwindow\" to \u{ab}event aevtrlqo\u{bb}",
    ];
    let mut last_error = String::new();
    for script in scripts {
        let mut command = Command::new("osascript");
        command.arg("-e").arg(script);
        match run(&mut command) {
            Ok(()) => return Ok(()),
            Err(e) => last_error = e,
        }
    }
    Err(format!("no working macOS lock method: {last_error}"))
}

#[cfg(target_os = "linux")]
fn lock_impl() -> Result<(), String> {
    let mut attempts: Vec<Command> = Vec::new();

    // logind (systemd): lock our own session when we know its id.
    let mut loginctl = Command::new("loginctl");
    loginctl.arg("lock-session");
    if let Ok(session) = std::env::var("XDG_SESSION_ID") {
        if !session.trim().is_empty() {
            loginctl.arg(session.trim());
        }
    }
    attempts.push(loginctl);

    // GNOME ScreenSaver calls (qdbus is Qt-flavored but ships widely;
    // dbus-send is the universal fallback).
    let mut qdbus_gnome = Command::new("qdbus");
    qdbus_gnome
        .args(["org.gnome.ScreenSaver", "/org/gnome/ScreenSaver", "Lock"]);
    attempts.push(qdbus_gnome);

    let mut dbus_gnome = Command::new("dbus-send");
    dbus_gnome.args([
        "--session",
        "--type=method_call",
        "--dest=org.gnome.ScreenSaver",
        "/org/gnome/ScreenSaver",
        "org.gnome.ScreenSaver.Lock",
    ]);
    attempts.push(dbus_gnome);

    // freedesktop ScreenSaver spec (Lock takes a uint32 timestamp).
    let mut qdbus_fdo = Command::new("qdbus");
    qdbus_fdo.args([
        "org.freedesktop.ScreenSaver",
        "/ScreenSaver",
        "Lock",
        "0",
    ]);
    attempts.push(qdbus_fdo);

    let mut dbus_fdo = Command::new("dbus-send");
    dbus_fdo.args([
        "--session",
        "--type=method_call",
        "--dest=org.freedesktop.ScreenSaver",
        "/ScreenSaver",
        "org.freedesktop.ScreenSaver.Lock",
        "uint32:0",
    ]);
    attempts.push(dbus_fdo);

    // Last resorts from other session stacks.
    let mut xdg = Command::new("xdg-screensaver");
    xdg.arg("lock");
    attempts.push(xdg);

    let mut xscreensaver = Command::new("xscreensaver-command");
    xscreensaver.arg("-lock");
    attempts.push(xscreensaver);

    let count = attempts.len();
    let mut last_error = String::new();
    for mut command in attempts {
        match run(&mut command) {
            Ok(()) => return Ok(()),
            Err(e) => last_error = e,
        }
    }
    Err(format!(
        "no working Linux lock mechanism ({count} tried): {last_error}"
    ))
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
fn lock_impl() -> Result<(), String> {
    Err("locking the screen is not supported on this platform".to_string())
}

/// Lock the device screen now. Called from the break overlay after the
/// user confirms the lock action (two-step confirm in the frontend).
#[tauri::command]
pub fn lock_screen() -> Result<(), String> {
    lock_impl()
}
