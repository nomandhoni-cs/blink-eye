# Native (GPUI) break screen: migration plan

Moving the break screen from a webview (WebKit) to GPUI (Metal) without losing
any behaviour. The webview screen stays in the app and is the fallback at every
step.

## How it works

```
scheduler (Tauri process)
  ├─ renderer = webview (default) ──► reminder_monitor_N windows
  └─ renderer = native (opt-in)
       └─ spawns itself: Blink-Eye --reminder
            stdin  ◄─ one JSON line of config
            stdout ──► ready | taskDone | skipped | finished
```

- One executable. `--reminder` branches in `main.rs` before Tauri starts.
- The child never writes app data. Skips, streaks, snooze limits and tasks go
  through the same Rust functions the webview calls.
- Webview takes over if the child fails to start, is not `ready` in 8 s, or
  exits mid-break without an event. It restarts the countdown.
- The child exits when its stdin closes, so a quit or crashed app cannot leave
  a full-screen window behind.
- Setting: `reminderRenderer` = `native` | `webview` in `appconfig.db`
  (Settings → Reminder → "Native break screen (beta)", on every desktop OS).
- **Only macOS has been built and tested.** Windows and Linux have the code but
  have never been compiled.
- `appTheme` is a new key mirroring the theme choice, because the child cannot
  read webview `localStorage`.

Code: `src-tauri/src/native_reminder.rs`, `reminder_scheduler.rs`,
`reminder-gpui/src/lib.rs`.

## Feature parity

| Feature | Native screen | Checked by |
|---|---|---|
| Interval, duration, message | same settings | automated (duration), manual (message) |
| All background styles, shuffle | same style table | automated: every scene runs; looks are manual |
| Free users get the plain screen | decided by the scheduler | manual M5 |
| Timer styles (circle, bar, dial, vertical) | yes | automated: runs; looks are manual |
| Skip, snooze limits, streaks | same functions | unit + manual M2 |
| Strict mode | skip hidden | manual M3 |
| Today's tasks, tick one off | same selection rules | unit (event) + manual M4 |
| End chime (premium) | same `done.mp3` | manual M6 |
| Multi-monitor (premium) | same gate | manual M7 |
| Theme light / dark / system | yes | manual M8 |
| Languages | same locale files; RTL uses the webview | unit + manual M9 |
| Update-available toast, screen time | yes | manual M1 |
| Task alerts and premium nudge held during a break | yes | manual M10 |
| Tray countdown, workday hours, pre-break alert | unchanged scheduler code | existing tests |

### Windows and Linux (untested)

- **Windows may fail to link.** GPUI and Tauri both embed a Windows resource
  with a manifest. This can break the release build, even with the setting off.
- **Linux builds need more packages** than the release workflows install
  (ALSA, xkbcommon, Wayland, XCB headers), so they are likely to fail as is.
- **Windows** uses a topmost pop-up, **X11** an override-redirect window,
  **Wayland** the overlay layer, or plain full screen where there is none
  (GNOME).

### Known differences

- **Previews** ("Preview break", theme cards) still use the webview.
- **No keyboard or VoiceOver support** on the skip button. Fix before this
  becomes the default.
- **Right-to-left languages** (Arabic, Persian, Hebrew, Urdu) stay on the
  webview until the native layout is mirrored.
- **Sleep during a break:** the native countdown uses wall time, so it may be
  over on wake and count as completed (M11).
- **Binary size** (arm64, 2.9.3): 33.4 MB → 60.7 MB, compressed 12.6 → 22.1 MB,
  so expect the download to grow by about 10 MB. `strip = true` in
  `src-tauri` would give 47.3 MB / 20.1 MB.

## Automated tests

```sh
cargo test --manifest-path src-tauri/Cargo.toml        # includes the supervisor tests
bun test tests
npx tsc --noEmit

cargo build --manifest-path src-tauri/Cargo.toml
python3 scripts/e2e-native-reminder.py --fullscreen     # child process, 31 cases
bun run dev                                             # separate terminal
python3 scripts/e2e-native-scheduler.py                 # whole app, ~4 min
```

The two e2e scripts need a macOS session with the screen on, and do not run in
CI. The scheduler script uses a temporary `HOME`; it checks a completed break,
fallback after the renderer is killed, and no orphaned overlay after the app
dies. Neither script can click or judge how a screen looks.

## Manual tests

Run on a packaged build (`bun run tauri build`). Set the interval to 1 minute,
and run each case with the setting **on**, then repeat M1–M4 with it **off** to
confirm the webview path did not change.

| # | Steps | Expected |
|---|---|---|
| M1 | Wait for a break | Covers menu bar and Dock; no second Dock icon; message, time, screen time, countdown correct; tray shows break, then restarts the interval; focus returns to your previous app |
| M2 | Press Skip on 4 breaks in one launch | First 3 close the screen and add to "snoozes"; streak resets; the 4th break has no Skip button |
| M3 | Turn on strict mode | No Skip button; Cmd+Q and Cmd+W do not close the break |
| M4 | Add 4 tasks due today, tick one during a break | Toast; fourth task appears; task is done in the Todo list right away |
| M5 | Expired trial, any style chosen | Plain screen, no chime |
| M6 | Premium, let a break finish | Chime plays in full; screen closes |
| M7 | Two displays, premium, multi-monitor on, then off | Both covered; overlay on primary only. Off: primary only |
| M8 | Theme light, dark, system (with macOS in each mode) | Break matches |
| M9 | Bengali, Hindi, Japanese, Thai; then Arabic | Text renders and fits; Arabic shows the webview screen |
| M10 | Task reminder due during a break | No popup over or under the break; it appears afterwards if still in grace |
| M11 | Close the lid mid-break, reopen | No stuck overlay; note whether it was counted |
| M12 | Unplug / plug a display mid-break | Break still ends; no leftover window |
| M13 | Another app in full screen; another Space | Break appears on top of it |
| M14 | Every background style, 20 s each | Looks like the webview version; smooth |
| M15 | Restart the app; check the setting and dashboard stats | Both persisted |

## Rollout

| Phase | Scope | Exit criteria |
|---|---|---|
| 0 (done) | Built, opt-in off by default, tested on macOS arm64 | — |
| 1 | Internal: macOS Apple silicon | M1–M15 pass; CI builds macOS (arm64, x86_64), Windows, Linux |
| 2 | Release as opt-in beta | One release with no stuck or missing breaks reported |
| 3 | Native previews, keyboard access, RTL | Those three differences closed |
| 4 | Default on macOS; webview kept as fallback | Phase 3 done |
| 5 | Turn on for Windows, then Linux (X11, Wayland) | Builds, then the same matrix per OS |

### Before merging

- [ ] CI release build for all four targets. Only macOS arm64 has been built.
      Adding GPUI also moved 55 shared crate versions up in `Cargo.lock`
      (including `tokio` and `zbus`).
- [ ] If Windows or Linux cannot be fixed in time, limit the `blink-eye-reminder`
      dependency and the settings switch to macOS before merging.
- [ ] M1–M4 with the setting off.
- [ ] Decide on `strip = true` for the size.

### Rollback

- One user: turn the switch off (takes effect at the next break).
- A release: remove the switch and ignore `reminderRenderer`. No data migration
  is needed; both keys are simply unused.
