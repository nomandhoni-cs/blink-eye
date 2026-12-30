# Window HTML entry points

Every HTML file here is a **standalone Vite entry**: at break time the Rust
scheduler spawns a native window that loads one of these pages directly
(`WebviewUrl::App("html/<name>.html")`), instead of routing through the main
app. Each file is a thin shell that mounts one React entry from `src/`:

| File | Mounts | Window |
| --- | --- | --- |
| `alert.html` | `src/alert.tsx` | Pre-break "break soon" pill popup |
| `task-alert.html` | `src/task-alert.tsx` | Small top-center task reminder popup |
| `premium-nudge.html` | `src/premium-nudge.tsx` | Standalone premium nudge window |
| `reminder-<style>.html` | `src/reminder-<style>.tsx` | Full-screen break screens, one entry per background theme |

Wiring rules when adding a new reminder background (full guide:
[docs/adding-reminder-background.md](../docs/adding-reminder-background.md)):

1. Add `html/reminder-<slug>.html` + `src/reminder-<slug>.tsx`.
2. Register the style in `src/backgrounds/registry.ts`.
3. Add an input row `"reminder-<slug>": "html/reminder-<slug>.html"` in
   `vite.config.ts`.
4. Add the style → entry mapping in `src-tauri/src/reminder_scheduler.rs`
   (`BACKGROUND_STYLE_TO_ENTRY`).

The build output mirrors this layout: `dist/html/<name>.html`, which is the
path the Rust windows load. Keep filenames in sync across all four places
above — they are plain strings on both sides of the Tauri boundary.
