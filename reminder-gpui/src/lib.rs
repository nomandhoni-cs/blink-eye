//! Native (GPUI) break screens. Used by the `blink-eye-reminder` binary and by
//! the desktop app's `--reminder` child process.

pub mod config;
mod countdown;
mod gfx;
mod i18n;
mod layout;
mod overlay;
mod paint;
mod scenes;
mod sound;
mod theme;
mod view;

use std::borrow::Cow;
use std::io::BufRead as _;

use anyhow::Result;
use gpui_kit::prelude::*;
use gpui_kit::*;

pub use config::{Config, Event, Task};
use view::{Background, ReminderView};

pub struct Options {
    pub config: Config,
    pub windowed: Option<(f32, f32)>,
    /// Background only, like `?minimal=true`.
    pub minimal: bool,
}

/// Entry point of the app's `--reminder` child: the config is one JSON line on
/// stdin, so task titles never show up in the process list. The host keeps the
/// pipe open; when it closes (the app quit or crashed) the overlay exits too,
/// so a full-screen window can never be orphaned.
pub fn run_hosted(windowed: Option<(f32, f32)>) -> Result<()> {
    let mut line = String::new();
    std::io::stdin().lock().read_line(&mut line)?;
    let config: Config = serde_json::from_str(&line)?;
    std::thread::spawn(|| {
        let mut rest = String::new();
        while std::io::stdin().lock().read_line(&mut rest).is_ok_and(|n| n > 0) {
            rest.clear();
        }
        std::process::exit(0);
    });
    run(Options { config, windowed, minimal: false })
}

/// The menu bar, Dock and other apps' full screen spaces must not be above the
/// break, and the child must not add a second Dock icon.
#[cfg(target_os = "macos")]
fn accessory_app() {
    use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};
    if let Some(mtm) = objc2::MainThreadMarker::new() {
        NSApplication::sharedApplication(mtm)
            .setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    }
}

/// Same window level and collection behaviour as the webview overlay.
#[cfg(target_os = "macos")]
fn raise_windows() {
    use objc2_app_kit::{NSApplication, NSScreenSaverWindowLevel, NSWindowCollectionBehavior};
    let Some(mtm) = objc2::MainThreadMarker::new() else {
        return;
    };
    for window in NSApplication::sharedApplication(mtm).windows() {
        window.setLevel(NSScreenSaverWindowLevel);
        window.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::FullScreenAuxiliary
                | NSWindowCollectionBehavior::Stationary,
        );
    }
}

fn background(config: &Config) -> Option<Background> {
    // Scenes are premium; a failed GPU setup still leaves a usable reminder.
    let gpu = gfx::Gpu::new()
        .inspect_err(|e| eprintln!("GPU unavailable: {e}"))
        .ok()?;
    let scene = scenes::create(&config.background_style, &gpu, config.theme != "light")
        .inspect_err(|e| eprintln!("scene failed: {e}"))
        .ok()??;
    Some(Background { gpu, scene, target: None })
}

fn open(
    options: WindowOptions,
    config: Config,
    minimal: bool,
    windowed: bool,
    cx: &mut App,
) -> gpui_kit::Task<Result<WindowHandle<ReminderView>>> {
    let background = background(&config);
    cx.open_window(options, move |window, cx| {
        window.activate_window();
        #[cfg(target_os = "macos")]
        if !windowed {
            window.toggle_simple_fullscreen();
        }
        #[cfg(not(target_os = "macos"))]
        let _ = windowed;
        cx.new(|cx| ReminderView::new(config, minimal, background, cx))
    })
}

fn on_wayland() -> bool {
    #[cfg(target_os = "linux")]
    return guess_compositor() == "Wayland";
    #[cfg(not(target_os = "linux"))]
    false
}

fn base_options(display: DisplayId, bounds: WindowBounds, kind: WindowKind) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(bounds),
        display_id: Some(display),
        titlebar: None,
        kind,
        ..Default::default()
    }
}

fn windowed_options(display: DisplayId, size: Size<Pixels>, cx: &mut App) -> WindowOptions {
    let bounds = Bounds::centered(Some(display), size, cx);
    base_options(display, WindowBounds::Windowed(bounds), WindowKind::Normal)
}

fn fullscreen_options(display: DisplayId, bounds: Bounds<Pixels>) -> WindowOptions {
    base_options(display, WindowBounds::Fullscreen(bounds), WindowKind::Normal)
}

/// The window that sits above everything else on one display.
fn overlay_options(display: DisplayId, bounds: Bounds<Pixels>) -> WindowOptions {
    // macOS: simple full screen (in `open`) hides the menu bar without moving
    // to a separate Space.
    if cfg!(target_os = "macos") {
        return base_options(display, WindowBounds::Windowed(bounds), WindowKind::PopUp);
    }
    // Wayland: windows cannot place or raise themselves, so ask the compositor
    // for its overlay layer, stretched to all four edges.
    #[cfg(target_os = "linux")]
    if on_wayland() {
        use gpui_kit::layer_shell::{Anchor, Layer, LayerShellOptions};
        let kind = WindowKind::LayerShell(LayerShellOptions {
            namespace: "blink-eye-break".into(),
            layer: Layer::Overlay,
            anchor: Anchor::TOP | Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT,
            exclusive_zone: Some(px(-1.)),
            ..Default::default()
        });
        return base_options(display, WindowBounds::Windowed(bounds), kind);
    }
    // Windows: topmost, no taskbar entry. X11: override-redirect, above panels.
    base_options(display, WindowBounds::Fullscreen(bounds), WindowKind::PopUp)
}

pub fn run(options: Options) -> Result<()> {
    let Options { config, windowed, minimal: background_only } = options;
    gpui_kit::platform::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx: &mut App| {
            gpui_kit::init(cx);
            #[cfg(target_os = "macos")]
            accessory_app();
            let fonts: [&[u8]; 5] = [
                include_bytes!("../assets/fonts/Geist_400Regular.ttf"),
                include_bytes!("../assets/fonts/Geist_500Medium.ttf"),
                include_bytes!("../assets/fonts/Geist_600SemiBold.ttf"),
                include_bytes!("../assets/fonts/Outfit_600SemiBold.ttf"),
                include_bytes!("../assets/fonts/Quicksand_600SemiBold.ttf"),
            ];
            if let Err(error) = cx.text_system().add_fonts(fonts.map(Cow::Borrowed).to_vec()) {
                eprintln!("fonts: {error}");
            }

            // One window per monitor; only the primary one gets the overlay.
            let primary = cx.primary_display().map(|d| d.id());
            let mut displays = cx.displays();
            displays.sort_by_key(|d| Some(d.id()) != primary);
            if windowed.is_some() || !config.all_displays {
                displays.truncate(1);
            }
            let mut pending = Vec::new();
            for (index, display) in displays.iter().enumerate() {
                let options = match windowed {
                    Some((w, h)) => windowed_options(display.id(), size(px(w), px(h)), cx),
                    None => overlay_options(display.id(), display.bounds()),
                };
                let minimal = background_only || index > 0;
                let window = open(options, config.clone(), minimal, windowed.is_some(), cx);
                let fallback = (windowed.is_none() && on_wayland())
                    .then(|| (display.id(), display.bounds(), config.clone(), minimal));
                pending.push((window, fallback));
            }
            cx.activate(true);
            cx.spawn(async move |cx| {
                let mut opened = 0;
                for (window, fallback) in pending {
                    let mut result = window.await.map(|_| ());
                    // GNOME has no layer shell; take an ordinary full screen window.
                    if let (Err(error), Some((id, bounds, config, minimal))) = (&result, fallback) {
                        eprintln!("no overlay layer ({error}); using full screen");
                        let window = cx.update(|cx| {
                            open(fullscreen_options(id, bounds), config, minimal, false, cx)
                        });
                        result = window.await.map(|_| ());
                    }
                    match result {
                        Ok(()) => opened += 1,
                        Err(error) => eprintln!("could not open window: {error}"),
                    }
                }
                if opened == 0 {
                    std::process::exit(1);
                }
                #[cfg(target_os = "macos")]
                if windowed.is_none() {
                    // After simple full screen has settled, which resets the level.
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(100))
                        .await;
                    cx.update(|_| raise_windows());
                }
                config::emit(Event::Ready);
            })
            .detach();
        });
    Ok(())
}
