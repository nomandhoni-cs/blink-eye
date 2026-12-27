# Escape twice to skip a break

During a break reminder, pressing **Escape twice in quick succession**
skips the current break — the same action as the “Skip this Time” button.
This document is the specification contributors should follow when
changing the behavior.

## Behavior

1. The countdown must be running. Escape does nothing during the initial
   “Ready?” splash/loading phase.
2. **First Escape press** shows a hint toast —
   “Press Escape again to skip this break” — and arms the shortcut for
   **1.5 seconds** (`ESCAPE_SKIP_WINDOW_MS` in
   `src/components/reminder/ReminderOverlay.tsx`).
3. **Second Escape press within the window** skips the break by calling
   the exact same code path as the skip button
   (`finishBreak(true)` → the `skip_reminder` Tauri command with
   `snoozed: true`, followed by closing all reminder windows). Scheduling
   consequences (when the next break occurs, snooze accounting) are
   therefore identical to clicking the button.
4. If the window expires, the shortcut disarms silently and the hint
   toast dismisses itself.

## On-screen affordance

A small, quiet line sits **directly above the current-time /
screen-on-time row** on every skin, in three parts split by thin
vertical separators, all in the same small static type (no shimmer):
“Press Esc twice to skip” (`reminderOverlay.escapeHintShort`) │
“N skipped this session” (`skipsDoneThisSession`, from
`get_break_stats`’ `snoozesSession`) │ “N left”
(`skipsLeft` / `skipsUnlimited` — the tighter of the remaining session
and daily snooze budgets, or “Unlimited left” when both limits are 0).
It is shown **only while skipping is allowed**
(`countdownStarted && !isStrictMode && canSnooze`) — in Strict Mode,
or once snoozes are exhausted, it does not render at all, exactly like
the Skip button. There is intentionally no keyboard button for this
shortcut; the button beside Skip is the lock-screen action (see
[lock-screen.md](lock-screen.md)).

## Permissions — the shortcut must never bypass the button

Double-Escape is armed **only while skipping is allowed**, using exactly
the same condition that shows the skip button:

| Situation | Skip button | Double-Escape |
| --- | --- | --- |
| Normal mode, snoozes remaining | Shown | Armed |
| **Strict Mode** on | Hidden | **Does nothing** (no hint, no skip) |
| Snooze limit reached for this session/day | Hidden | **Does nothing** |

Rationale: Strict Mode is an explicit user commitment not to skip, and
the snooze limit is a pacing rule. A keyboard shortcut must not become a
back door around either. If the skip-button rules ever change, update
the Escape gate (`!isStrictMode && canSnooze`) in the same change.

## Input guards

- **Key repeat ignored** (`event.repeat`): holding Escape down produces
  repeated keydown events; only deliberate, separate presses count.
- **Modified presses ignored**: Escape with Ctrl, Cmd/⌘, or Alt held
  (browser/OS shortcuts) does not arm or confirm.
- **Double-invoke guard**: once a skip is in flight, further Escape
  presses (or a click race with the button) cannot invoke
  `skip_reminder` a second time.
- The listener and its disarm timer are cleaned up on unmount, and the
  hint toast is dismissed whenever the shortcut disarms or the overlay
  unmounts.

## Internationalization

The hint text lives at `reminderOverlay.pressEscapeAgain`. It is
currently translated in `src/i18n/locales/en.json`; other locales fall
back to English via i18next’s `fallbackLng` until the key is translated.
When adding a locale translation, add the same key to that locale file.

## Accessibility notes

- Double-Escape is a *supplement* to the visible skip button, never the
  only way to skip: the button remains the primary, discoverable control
  for mouse, touch, and switch-device users.
- The two-press requirement protects against accidental single-keypress
  dismissal of a break the user may not have seen yet (e.g. Escape meant
  for another app/window).
