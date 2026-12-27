# Lock screen from the break screen

During a break reminder, a small round **lock-icon button sits beside
“Skip this Time”** on every timer skin (Circle, Dial, Bar, Vertical).
Activating it locks the device’s OS screen, so the user can lock up and
walk away instead of watching the countdown. This document describes
the behavior and the cross-platform implementation.

## Behavior

- The button is shown whenever a break countdown is running — including
  in **Strict Mode** and after the snooze limit is reached. Locking the
  screen does not escape or shorten the break; it respects it, so
  unlike skipping it is **not** gated by Strict Mode or snooze rules.
  (In Strict Mode the lock button simply appears without a Skip button
  next to it.)
- Locking is a **two-step confirm**, mirroring double-Escape-to-skip:
  1. First click arms the action for **1.5 seconds**
     (`LOCK_CONFIRM_WINDOW_MS` in
     `src/components/reminder/ReminderOverlay.tsx`) and shows the hint
     toast “Click lock again to lock your screen”.
  2. A second click inside the window invokes the `lock_screen` Tauri
     command. If no second click lands in time, the action disarms
     silently.
- The lock state machine is fully separate from the Escape shortcut:
  Escape never confirms a lock, and the lock button never skips.
- If locking fails on the current system, an error toast explains that
  locking isn’t available (“Couldn’t lock the screen on this device”)
  and the break continues untouched.
- Locking the screen does not skip, snooze, or otherwise reschedule
  anything; the scheduler treats the break exactly as it would if the
  user had locked the machine manually.

## Implementation (`src-tauri/src/screen_lock.rs`)

A single `lock_screen` command implemented with `std::process::Command`
only — no platform crates — spawning each OS’s own lock mechanism:

| Platform | Mechanism (first success wins) |
| --- | --- |
| Windows | `rundll32.exe user32.dll,LockWorkStation` |
| macOS | `osascript` System Events keystroke Ctrl+Cmd+Q; fallback: `loginwindow` lock event (`aevtrlqo`) |
| Linux | Fallback chain: `loginctl lock-session` (scoped to `$XDG_SESSION_ID` when set) → GNOME ScreenSaver via `qdbus`/`dbus-send` → freedesktop ScreenSaver via `qdbus`/`dbus-send` → `xdg-screensaver lock` → `xscreensaver-command -lock` |

### Platform caveats

- **macOS:** the Ctrl+Cmd+Q keystroke method requires an Accessibility
  grant for Blink Eye (System Settings → Privacy & Security →
  Accessibility); without it `osascript` fails and the `loginwindow`
  event fallback is tried. Behavior can vary by macOS version.
- **Linux:** there is no single lock API; success depends on the
  session manager/desktop in use (logind, GNOME, KDE, XScreenSaver).
  The fallback chain covers the common cases, and total failure is
  reported to the user via the error toast rather than silently.
- **Windows:** `LockWorkStation` is the standard user32 lock entry
  point and works regardless of desktop shell.

## Internationalization

Strings live under `reminderOverlay` in
`src/i18n/locales/en.json`: `lockScreen` (tooltip/aria-label),
`pressLockAgain` (confirm hint), `lockScreenFailed` (error toast).
Other locales fall back to English until translated.
