# Blink Eye — Tauri Command API Reference

All commands are invoked from the frontend via `invoke("command_name", { ...args })` from `@tauri-apps/api/core`.

---

## Architecture Overview

The app has seven Rust modules that expose Tauri commands:

| Module | Responsibility | Commands |
|--------|---------------|----------|
| `lib.rs` | App setup, tray menu, greeting | `greet`, `check_minimized_argument` |
| `crypto.rs` | Encryption, install data, license, config, trial | 10 commands |
| `reminder_scheduler.rs` | Break scheduling, tray timer, window spawning | 4 commands |
| `data_backup.rs` | Export/import user data zip archives | 2 commands |
| `snooze_tracker.rs` | Break streak and snooze limits | 2 commands |
| `premium_nudge.rs` | Premium nudge eligibility, window spawning | 6 commands |
| `task_reminders.rs` | Free task reminder scheduler, popup, todo navigation | 4 commands |

**Data flow:**

```
Frontend (React/TypeScript)
  │  invoke("command_name", { args })
  ▼
Tauri IPC Bridge
  │
  ▼
Rust Commands
  ├── crypto.rs: encrypts/decrypts data, reads SQLite
  ├── reminder_scheduler.rs: runs 1s tick loop, spawns break windows
  ├── task_reminders.rs: runs 30s tick loop, spawns task popups
  ├── data_backup.rs: zips/restores app data directory files
  └── lib.rs: manages tray menu, app lifecycle
```

**Scheduler flow:**

```
reminder_scheduler.rs (tokio async loop, 1s tick)
  │
  ├── Reads settings from appconfig.db
  ├── Checks screen on/off (screen_time_tracker)
  ├── Checks workday window (chrono)
  ├── Sends countdown to tray via mpsc channel
  ├── Shows "before alert" 15s before break
  └── Spawns WebviewWindow when break starts
        │
        ├── Primary:   /reminder-{style}.html?config=...
        └── Secondary: /reminder-{style}.html?minimal=true&config=...
              (same per-style entry; overlay omitted when minimal=true)
```

---

## Table of Contents

- [lib.rs](#librs)
  - [greet](#greet)
  - [check_minimized_argument](#check_minimized_argument)
- [crypto.rs](#cryptors)
  - [ensure_install_data](#ensure_install_data)
  - [get_install_date](#get_install_date)
  - [get_license_info](#get_license_info)
  - [store_license_data](#store_license_data)
  - [update_license_fields](#update_license_fields)
  - [get_config_bool](#get_config_bool)
  - [get_config_string](#get_config_string)
  - [get_reminder_settings](#get_reminder_settings)
  - [update_reminder_setting](#update_reminder_setting)
  - [get_trial_info](#get_trial_info)
- [reminder_scheduler.rs](#reminder_schedulerrs)
  - [skip_reminder](#skip_reminder)
  - [refresh_reminder_scheduler_settings](#refresh_reminder_scheduler_settings)
  - [show_reminder_now](#show_reminder_now)
  - [get_next_reminder_info](#get_next_reminder_info)
- [data_backup.rs](#data_backuprs)
  - [export_user_data](#export_user_data)
  - [import_user_data](#import_user_data)
- [snooze_tracker.rs](#snooze_trackerrs)
  - [get_break_stats](#get_break_stats)
  - [get_weekly_break_report](#get_weekly_break_report)
- [premium_nudge.rs](#premium_nudgers)
  - [get_premium_nudge_state](#get_premium_nudge_state)
  - [record_premium_nudge_event](#record_premium_nudge_event)
  - [maybe_show_premium_nudge](#maybe_show_premium_nudge)
  - [close_premium_nudge](#close_premium_nudge)
  - [open_activate_license](#open_activate_license)
  - [debug_preview_nudge_window](#debug_preview_nudge_window)
- [task_reminders.rs](#task_remindersrs)
  - [show_task_reminder](#show_task_reminder)
  - [preview_task_reminder](#preview_task_reminder)
  - [open_todo_from_alert](#open_todo_from_alert)
  - [complete_task_from_alert](#complete_task_from_alert)

---

## lib.rs

### `greet`

```ts
invoke("greet", { name: string }) → string
```

Returns a greeting message. Used for testing Tauri IPC.

**Parameters:**

| Name | Type | Description |
|------|------|-------------|
| `name` | `string` | Name to greet |

**Returns:** `string` — e.g. `"Hello, John! You've been greeted from Rust!"`

---

### `check_minimized_argument`

```ts
invoke("check_minimized_argument") → string
```

Checks if the app was launched with the `--minimized` CLI argument (used by autostart).

**Parameters:** None

**Returns:** `"minimized"` or `"fullScreen"`

---

## crypto.rs

### `ensure_install_data`

```ts
invoke("ensure_install_data") → void
```

Initializes the install date on first launch. Creates the `user_data` table in `basicapplicationdata.db`, generates a random 21-character password, encrypts today's date, and stores it. No-ops if data already exists.

Called automatically at app startup and during onboarding.

**Parameters:** None

**Returns:** `void`

**Errors:** Returns `Err(String)` if DB operations or encryption fails.

---

### `get_install_date`

```ts
invoke("get_install_date") → string | null
```

Retrieves and decrypts the install date from `basicapplicationdata.db`.

**Parameters:** None

**Returns:** `string | null` — Decrypted date in `YYYY-MM-DD` format, or `null` if not found.

---

### `get_license_info`

```ts
invoke("get_license_info") → LicenseInfo
```

Retrieves and decrypts license data from `blink_eye_license.db`. Uses the encryption password stored in `basicapplicationdata.db`.

**Parameters:** None

**Returns:**

```ts
interface LicenseInfo {
  license_key: string | null  // Full decrypted license key
  status: string | null       // "active", "inactive", "disabled", etc.
  is_paid: boolean            // true if status === "active"
  last_validated: string | null // YYYY-MM-DD of last validation
}
```

---

### `store_license_data`

```ts
invoke("store_license_data", { data: LicenseApiPayload }) → void
```

Stores full license data from the LemonSqueezy API response. Encrypts all fields before writing to `blink_eye_license.db`.

**Parameters:**

| Name | Type | Description |
|------|------|-------------|
| `data` | `object` | Raw API response from `/activate-license` |

Expected shape of `data`:

```ts
{
  license_key: {
    key: string,
    status: string,
    activation_limit: string,
    activation_usage: string,
    created_at: string,
    expires_at: string,
    test_mode: string
  },
  meta: {
    store_id: number,
    order_id: string,
    order_item_id: string,
    variant_name: string,
    product_name: string,
    customer_name: string,
    customer_email: string
  },
  instance?: {
    name: string
  }
}
```

**Returns:** `void`

**Errors:** `Err("No encryption password found in user_data")` if install data is missing.

---

### `update_license_fields`

```ts
invoke("update_license_fields", { fields: Record<string, string> }) → void
```

Updates specific license fields with encrypted values. Used for status updates and validation date tracking.

**Parameters:**

| Name | Type | Description |
|------|------|-------------|
| `fields` | `object` | Key-value pairs to update. Keys must be valid column names in the `licenses` table. |

Example:

```ts
await invoke("update_license_fields", {
  fields: {
    status: "active",
    last_validated: "2026-07-07"
  }
})
```

**Returns:** `void`

**Valid column names:** `license_key`, `status`, `activation_limit`, `activation_usage`, `created_at`, `expires_at`, `test_mode`, `instance_name`, `store_id`, `order_id`, `order_item_id`, `variant_name`, `product_name`, `customer_name`, `customer_email`, `last_validated`

Any other key is rejected with `Err("Unknown license field: <key>")`.

---

### `get_config_bool`

```ts
invoke("get_config_bool", { key: string, default_value: boolean }) → boolean
```

Reads a boolean value from the `config` table in `appconfig.db`. Generic — accepts any key.

**Parameters:**

| Name | Type | Description |
|------|------|-------------|
| `key` | `string` | Config key to look up (e.g. `"usingStrictMode"`, `"useCircleProgressTimerStyle"`) |
| `default_value` | `boolean` | Value to return if key doesn't exist |

**Returns:** `boolean`

---

### `get_config_string`

```ts
invoke("get_config_string", { key: string }) → string | null
```

Reads a string value from the `config` table in `appconfig.db`. Generic — accepts any key.

**Parameters:**

| Name | Type | Description |
|------|------|-------------|
| `key` | `string` | Config key to look up |

**Returns:** `string | null`

---

### `get_reminder_settings`

```ts
invoke("get_reminder_settings") → ReminderSettingsInfo
```

Reads reminder configuration from `appconfig.db`. Returns all four reminder fields together (interval, duration, text, background style). Wrapper around `get_config_string` for convenience.

**Parameters:** None

**Returns:**

```ts
interface ReminderSettingsInfo {
  intervalMins: number | null     // Break interval in minutes
  durationSecs: number | null     // Break duration in seconds
  reminderText: string | null     // Text shown during breaks
  backgroundStyle: string | null  // Theme/style ID for reminder windows
}
```

---

### `update_reminder_setting`

```ts
invoke("update_reminder_setting", { key: string, value: string }) → void
```

Sets a value for any key in the `config` table of `appconfig.db`. Upserts (insert or update). 

Despite the name, this is the **generic write path** for appconfig.db — used for any setting, not only reminder-related ones.

**Reminders/scheduling keys:**
- `blinkEyeReminderInterval` — break interval in minutes
- `blinkEyeReminderDuration` — break duration in seconds
- `blinkEyeReminderScreenText` — break message
- `pomodoroStyleBreak` — Pomodoro mode flag (`"true"` / `"false"`)
- `previousblinkEyeReminderDuration` / `previousblinkEyeReminderInterval` — saved values before Pomodoro toggle

**Style keys:**
- `reminderBackgroundStyle` — selected background for break windows
- `reminderBackgroundStylePreview` — preview-only style (until saved)
- `screenSaverBackgroundStyle` — screensaver style

**Autostart keys:**
- `isRunOnStartUpEnabledByDefault` — whether the user has been auto-enabled once

**Other keys:**
- `usageTimeLimit` — daily usage limit in hours (chart)

**Parameters:**
- `key` — Config key string
- `value` — New value as string (numbers are converted via `String(x)` before invoking)

**Returns:** `void`

> ⚠️ After updating `blinkEyeReminderInterval`, `blinkEyeReminderDuration`, or `blinkEyeReminderScreenText`, also call `refresh_reminder_scheduler_settings` so the scheduler picks up the changes without restarting.

---

### `get_trial_info`

```ts
invoke("get_trial_info") → TrialInfo
```

Computes trial status from the stored install date. 7-day trial window.

**Parameters:** None

**Returns:**

```ts
interface TrialInfo {
  install_date: string | null    // YYYY-MM-DD
  days_remaining: number         // 0 if expired or no data
  is_active: boolean             // true if trial is ongoing
  clock_manipulated: boolean     // true if system clock is before install date
}
```

---

## reminder_scheduler.rs

### `skip_reminder`

```ts
invoke("skip_reminder", { snoozed?: boolean }) → void
```

Ends the current break. Pass `snoozed: true` when the user clicks Skip (counts toward limits and resets the streak). Pass `snoozed: false` or omit when the timer finishes naturally (increments the break streak).

**Parameters:**
- `snoozed` — Optional. `true` = user skipped; `false` = break completed.

**Returns:** `void`

**Errors:** `Err("Snooze limit reached for this session or today.")` when `snoozed: true` but the session/day snooze limit is exhausted. The break stays open in that case.

---

### `refresh_reminder_scheduler_settings`

```ts
invoke("refresh_reminder_scheduler_settings") → void
```

Reloads reminder settings (`reminderBackgroundStyle`, `blinkEyeReminderInterval`, `blinkEyeReminderDuration`, `blinkEyeReminderScreenText`, workday config) from `appconfig.db` and reschedules the next reminder without restarting.

**When to call:**
After any write to `blinkEyeReminderInterval`, `blinkEyeReminderDuration`, `blinkEyeReminderScreenText`, or `pomodoroStyleBreak`. Without this call the running scheduler keeps using the cached settings until next reload.

**Example:**
```ts
await invoke("update_reminder_setting", { key: "blinkEyeReminderInterval", value: "25" });
await invoke("refresh_reminder_scheduler_settings");
```

**Parameters:** None

**Returns:** `void`

---

### `show_reminder_now`

```ts
invoke("show_reminder_now") → void
```

Immediately shows a reminder window (bypasses the timer).

**Parameters:** None

**Returns:** `void`

---

### `get_next_reminder_info`

```ts
invoke("get_next_reminder_info") → NextReminderInfo
```

Returns the current state of the reminder scheduler including time until next break.

**Parameters:** None

**Returns:**

```ts
interface NextReminderInfo {
  nextReminderInSecs: number  // seconds until next break (0 if on break or imminent)
  intervalSecs: number        // total interval between breaks (e.g. 1200 = 20 min)
  isOnBreak: boolean          // whether a break is currently active
  isInsideWorkday: boolean    // whether we're within configured workday hours
  durationSecs: number        // break duration in seconds (e.g. 20)
}
```

**Example:**

```ts
const info = await invoke("get_next_reminder_info");
// { nextReminderInSecs: 847, intervalSecs: 1200, isOnBreak: false, ... }
// → next break in ~14 minutes
```

---

## snooze_tracker.rs

### `get_break_stats`

```ts
invoke("get_break_stats") → BreakStats
```

Returns break streak, snooze usage, and limit info for the dashboard and overlay.

**Parameters:** None

**Returns:**

```ts
interface BreakStats {
  breakStreak: number
  bestBreakStreak: number
  snoozesToday: number
  snoozesSession: number
  snoozesAllowedPerSession: number  // 0 = unlimited
  snoozesAllowedPerDay: number      // 0 = unlimited
  canSnooze: boolean
  totalBreaksCompleted: number
  totalSnoozes: number
}
```

**Config keys** (via `update_reminder_setting`):
- `snoozesAllowedPerSession` — Max skips until app restart (`0` = unlimited)
- `snoozesAllowedPerDay` — Max skips per calendar day (`0` = unlimited)

---

### `get_weekly_break_report`

```ts
invoke("get_weekly_break_report") → WeeklyBreakReport
```

Returns the last 7 days of full breaks vs snoozes for the dashboard chart and CSV export.

**Parameters:** None

**Returns:**

```ts
interface WeeklyBreakReport {
  days: Array<{
    date: string
    label: string      // e.g. "Mon"
    completed: number
    snoozed: number
  }>
  totalCompleted: number
  totalSnoozed: number
}
```

---

## premium_nudge.rs

Standalone `premium_nudge` window (`html/premium-nudge.html`, 420×600, single-instance, overlay title bar on macOS) for the premium purchase reminder. Evaluation lives in Rust so triggers fire even when the main window is hidden in the tray. Never evaluated at launch — only post-activity triggers (`skip_reminder` post-break hook plus frontend hints).

### `get_premium_nudge_state`

```ts
invoke("get_premium_nudge_state") → PremiumNudgeState
```

Read-only eligibility check combining live trial/license state with persisted caps, snooze, and opt-out. Records nothing.

**Parameters:** None

**Returns:**

```ts
interface PremiumNudgeState {
  eligible: boolean
  reason: string  // eligible | disabled | paid_user | clock_skew | onboarding
                  // | unknown_date | trial_too_early | snoozed | session_cap
                  // | cooldown | monthly_cap | lifetime_cap
                  // | trial_unavailable | license_unavailable
  variant: string | null  // trial_ending | expired | winback (when eligible)
  lastShown: string | null
  showCount30d: number
  showCountLifetime: number
  snoozedUntil: string | null
}
```

There is deliberately no permanent opt-out — snooze ("Remind me later") is always one click away.

---

### `record_premium_nudge_event`

```ts
invoke("record_premium_nudge_event", { event: string }) → void
```

Records a nudge lifecycle event. `snoozed` sets a 7-day snooze.

**Parameters:**
- `event` — `shown` | `dismissed` | `snoozed` | `converted_intent`

---

### `maybe_show_premium_nudge`

```ts
invoke("maybe_show_premium_nudge", { trigger: string }) → NudgeTriggerResult
```

Evaluates a post-activity trigger and schedules the nudge window (~5s grace delay, one 60s conflict re-check). Returns immediately; never blocks. An open break, `before_alert`, `support_reminder`, or existing nudge window suppresses the spawn, and a break starting later closes the nudge. The chosen variant is passed to the window as `html/premium-nudge.html?variant=<variant>`.

**Parameters:**
- `trigger` — `break_completed` | `break_dismissed` | `stats_viewed` | `settings_saved` | `support_closed`

**Returns:**

```ts
interface NudgeTriggerResult {
  accepted: boolean  // evaluation passed and a spawn was scheduled
  reason: string     // scheduled | recheck_scheduled | <suppression reason>
}
```

---

### `close_premium_nudge`

```ts
invoke("close_premium_nudge", { event: string }) → void
```

Records a nudge-window button event, then closes the window. Accepts `dismissed` | `snoozed` | `converted_intent`.

**Parameters:**
- `event` — Button event to record before closing

---

### `open_activate_license`

```ts
invoke("open_activate_license") → void
```

Records `converted_intent`, closes the nudge window, and shows/focuses the main window at the license activation page (emits `open-activate-license` for the frontend router).

**Parameters:** None

---

### `debug_preview_nudge_window`

```ts
invoke("debug_preview_nudge_window") → void
```

DEV-ONLY: opens the nudge window immediately (with the user's current variant), bypassing eligibility and caps, so copy and layout can be previewed without waiting out the trial grace period. Records nothing and trips no guards. Release builds always reject this command.

**Parameters:** None

---

## data_backup.rs

Exports and imports a zip archive of user settings, screen time, and todos.

**Included files:** `appconfig.db`, `UserScreenTime.db`, `UserLocalTodoList.db`

**Excluded (stay on this device):** `basicapplicationdata.db`, `blink_eye_license.db`, `userScreenOnTime.json`

> ⚠️ Import replaces the included files. A pre-import copy is saved to `{app_data}/.backup-before-import-{timestamp}/`. Relaunch the app after import so database connections reload.

### `export_user_data`

```ts
invoke("export_user_data", { destinationPath: string }) → ExportUserDataResult
```

Creates a `.zip` backup of settings, screen time, and todos.

**Parameters:**
- `destinationPath` — Absolute path for the output `.zip` file

**Returns:**

```ts
interface ExportUserDataResult {
  path: string        // path written
  file_count: number  // number of data files included
}
```

**Example:**

```ts
import { save } from "@tauri-apps/plugin-dialog";

const path = await save({
  defaultPath: "blink-eye-backup.zip",
  filters: [{ name: "Blink Eye Backup", extensions: ["zip"] }],
});
if (path) {
  await invoke("export_user_data", { destinationPath: path });
}
```

---

### `import_user_data`

```ts
invoke("import_user_data", { sourcePath: string }) → ImportUserDataResult
```

Restores settings, screen time, and todos from a backup zip.

**Parameters:**
- `sourcePath` — Absolute path to a `.zip` from `export_user_data`

**Returns:**

```ts
interface ImportUserDataResult {
  file_count: number  // number of files restored
  backup_dir: string  // folder with pre-import copy of replaced files
}
```

**Example:**

```ts
import { open } from "@tauri-apps/plugin-dialog";
import { relaunch } from "@tauri-apps/plugin-process";

const path = await open({
  filters: [{ name: "Blink Eye Backup", extensions: ["zip"] }],
});
if (path && !Array.isArray(path)) {
  await invoke("import_user_data", { sourcePath: path });
  await invoke("refresh_reminder_scheduler_settings");
  await relaunch();
}
```

---

## task_reminders.rs

All four commands are available to free users — to-dos and their reminders are
not license-gated. `TaskReminderScheduler` owns the 30-second tick loop and all
eligibility/de-duplication rules in Rust; React only persists tasks/settings,
renders the popup and listens for `todo-updated`.

### `show_task_reminder`

```ts
invoke("show_task_reminder", {
  payload: {
    taskId: number,
    title: string,
    messageKey: string,
    kind: "due" | "before" | "nudge" | "preview",
    dueAt?: string | null,
    leadMinutes?: number | null,
  },
}) → void
```

`messageKey` is an i18n key (`taskAlert.dueMessage`, `taskAlert.beforeMessage`,
`taskAlert.nudgeMessageA` …) resolved by the popup, so reminders follow the
app's selected language. `leadMinutes` supplies the {{minutes}} interpolation
for a "coming up" popup.

Shows one transparent pill on the primary monitor, skipping when a break or
pre-break alert is already open. An older task popup is replaced, never stacked.

**Returns:** `void` on success, or error string on failure.

---

### `preview_task_reminder`

```ts
invoke("preview_task_reminder") → void
```

Shows the same popup with sample content, used by the "Preview pop-up" button
in the Todo List so the reminder style can be checked before a task is due.

**Returns:** `void` on success, or error string on failure.

---

### `open_todo_from_alert`

```ts
invoke("open_todo_from_alert") → void
```

Closes the popup, shows and focuses the main window, then emits
`open-todo-list` so the router navigates to `/todoList`.

**Returns:** `void` on success, or error string on failure.

---

### `complete_task_from_alert`

```ts
invoke("complete_task_from_alert", { taskId: number }) → void
```

Marks the task done in `UserLocalTodoList.db`, closes the popup, and emits
`todo-updated` so the dashboard, list and break overlay refresh. It returns an
error if the row no longer exists, so a stale popup cannot create a new task.

**Parameters:**

- `taskId` — id of the task to complete

**Returns:** `void` on success, or error string on failure.

---

## Database Schema

### `basicapplicationdata.db` → `user_data`

| Column | Type | Description |
|--------|------|-------------|
| `id` | `INTEGER` | Always `1` |
| `unique_nano_id` | `TEXT` | 21-char random password (encryption key) |
| `data` | `TEXT` | JSON `EncryptedPayload` containing the install date |

### `blink_eye_license.db` → `licenses`

| Column | Type | Description |
|--------|------|-------------|
| `id` | `INTEGER` | Always `1` |
| `license_key` | `TEXT` | Encrypted license key |
| `status` | `TEXT` | Encrypted status |
| `activation_limit` | `TEXT` | Encrypted |
| `activation_usage` | `TEXT` | Encrypted |
| `created_at` | `TEXT` | Encrypted |
| `expires_at` | `TEXT` | Encrypted |
| `test_mode` | `TEXT` | Encrypted |
| `instance_name` | `TEXT` | Encrypted |
| `store_id` | `TEXT` | Encrypted |
| `order_id` | `TEXT` | Encrypted |
| `order_item_id` | `TEXT` | Encrypted |
| `variant_name` | `TEXT` | Encrypted |
| `product_name` | `TEXT` | Encrypted |
| `customer_name` | `TEXT` | Encrypted |
| `customer_email` | `TEXT` | Encrypted |
| `last_validated` | `TEXT` | Encrypted |

### `appconfig.db` → `config`

Generic key/value store for all app settings. Replaces the legacy Tauri `store.json`, `ReminderThemeStyle.json`, `ReminderThemePreviewStyle.json`, `ScreenSaverStyle.json`, and `initialSetupConfig.json` files.

| Column | Type | Description |
|--------|------|-------------|
| `key` | `TEXT` (PRIMARY KEY) | Config key |
| `value` | `TEXT` | Config value (stored as string; numbers/booleans are stringified) |

**Known keys:**

| Key | Type | Default | Purpose |
|-----|------|---------|---------|
| `blinkEyeReminderInterval` | number | `20` | Break interval (minutes) |
| `blinkEyeReminderDuration` | number | `20` | Break duration (seconds) |
| `blinkEyeReminderScreenText` | string | `"Pause! Look into..."` | Break message |
| `previousblinkEyeReminderDuration` | number | `20` | Saved duration before Pomodoro |
| `previousblinkEyeReminderInterval` | number | `20` | Saved interval before Pomodoro |
| `pomodoroStyleBreak` | bool | `"false"` | Pomodoro mode flag |
| `reminderBackgroundStyle` | string | `"shuffle"` | Selected reminder background. `shuffle` picks a different animated scene on every break (premium only; free/expired users always get `default`) |
| `reminderBackgroundStylePreview` | string | `"shuffle"` | Preview-only reminder style, saved when a free user taps a theme card |
| `screenSaverBackgroundStyle` | string | `"freesprit"` | Selected screensaver style |
| `isRunOnStartUpEnabledByDefault` | bool | `"true"` | AutoStart once-enabled flag |
| `usageTimeLimit` | number | `8` | Daily usage limit (hours) |
| `screenOnTimeLimit` | number | `8` | Daily screen-on limit (hours) |
| `usingStrictMode` | bool | `"false"` | Hide Skip button during break |
| `reminderTimerStyle` | string | — (absent = from `useCircleProgressTimerStyle`) | Break countdown style: `circle`, `bar`, `dial`, or `vertical` |
| `useCircleProgressTimerStyle` | bool | `"true"` | Legacy circle/bar switch; fallback when `reminderTimerStyle` is unset, kept in sync when the style is picked |
| `isMultiMonitorEnabled` | bool | `"false"` | Show breaks on all monitors |
| `isWorkdayEnabled` | bool | `"false"` | Restrict breaks to workday |
| `isUpdateAvailable` | bool | `"false"` | Update available toast flag |
| `isUserOnboarded` | bool | `"false"` | Onboarding state |
| `blinkEyeWorkday` | JSON | Mon–Fri 9–17 | Per-day start/end hours |
| `accentColor` / `selectedTheme` | string | — | UI accent / theme setting |
| `premiumNudgeEnabled` | bool | `"true"` (absent = on) | Kill-switch for the premium nudge |
| `premiumNudgeLastShownAt` | date | — | Last nudge show (YYYY-MM-DD) |
| `premiumNudgeShowDates` | JSON | `[]` | Show-date history (YYYY-MM-DD array) |
| `premiumNudgeSnoozedUntil` | date | — | Snooze end (YYYY-MM-DD) |
| `todoTaskRemindersEnabled` | bool | `"true"` (absent = on) | Free task pop-ups kill-switch |
| `todoQuietStartHour` | number | `22` | Quiet-hours start (inclusive, 0–23) |
| `todoQuietEndHour` | number | `8` | Quiet-hours end (exclusive, 0–23) |

### `UserLocalTodoList.db` → `todos`

To-dos are free and local-only. `deadline` kept its legacy locale-string format
for old rows; new rows store `YYYY-MM-DD`. `due_at` is the combined local
datetime (`YYYY-MM-DDTHH:mm`) used by the reminder engine.

| Column | Type | Description |
|--------|------|-------------|
| `id` | `INTEGER` (PRIMARY KEY) | Task id |
| `title` | `TEXT` | Task title |
| `details` | `TEXT` | Optional notes |
| `deadline` | `TEXT` | Optional due day |
| `reminder_time` | `TEXT` | Optional `HH:mm` due time |
| `due_at` | `TEXT` | Optional local ISO datetime for the reminder |
| `status` | `TEXT` | `pending` or `done` |
| `created_at` | `TEXT` | Creation timestamp |

### `UserLocalTodoList.db` → `task_reminder_events`

One row per task/kind/day. The primary key is the de-duplication guarantee for
"never show the same reminder twice".

| Column | Type | Description |
|--------|------|-------------|
| `task_id` | `INTEGER` | Task id |
| `kind` | `TEXT` | `due` or `nudge` |
| `day` | `TEXT` | Local `YYYY-MM-DD` |
| `action_key` | `TEXT` | `due_at|lead_minutes` for a scheduled popup, empty for a daily nudge; `kind` is `due:<action_key>` to keep occurrences distinct under the existing primary key |
| `created_at` | `TEXT` | Timestamp |

---

### Encryption Format

All encrypted values use `EncryptedPayload`:

```json
{
  "iv": [12 random bytes],
  "data": [ciphertext + 16-byte auth tag]
}
```

Algorithm: AES-256-GCM with PBKDF2-derived key (100k iterations, SHA-256, salt `"unique_salt"`).
