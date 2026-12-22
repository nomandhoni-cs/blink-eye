//! `blink-eye-reminder`: the break screens, rendered natively with GPUI.
//!
//! ```text
//! blink-eye-reminder --config '{"backgroundStyle":"galaxy","durationSecs":20}'
//! blink-eye-reminder --style iridescence --timer dial --windowed 1280x720
//! ```

mod config;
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

use anyhow::{Context as _, Result, bail};
use gpui_kit::prelude::*;
use gpui_kit::*;

use config::Config;
use view::{Background, ReminderView};

struct Args {
    config: Config,
    windowed: Option<(f32, f32)>,
    /// Background only, like `?minimal=true`.
    minimal: bool,
}

fn parse_args() -> Result<Args> {
    let mut config = Config::default();
    let mut windowed = None;
    let mut minimal = false;
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let mut value = || args.next().with_context(|| format!("{flag} needs a value"));
        match flag.as_str() {
            "--config" => config = serde_json::from_str(&value()?)?,
            "--minimal" => minimal = true,
            "--style" => config.background_style = value()?,
            "--timer" => config.timer_style = value()?,
            "--theme" => config.theme = value()?,
            "--windowed" => {
                let value = value()?;
                let (w, h) = value.split_once('x').context("--windowed WIDTHxHEIGHT")?;
                windowed = Some((w.parse()?, h.parse()?));
            }
            other => bail!("unknown argument {other}"),
        }
    }
    Ok(Args { config, windowed, minimal })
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

fn main() -> Result<()> {
    let Args { config, windowed, minimal: background_only } = parse_args()?;
    gpui_kit::platform::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx: &mut App| {
            gpui_kit::init(cx);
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
            if windowed.is_some() {
                displays.truncate(1);
            }
            for (index, display) in displays.iter().enumerate() {
                let (bounds, kind) = match windowed {
                    Some((w, h)) => (
                        WindowBounds::Windowed(Bounds::centered(Some(display.id()), size(px(w), px(h)), cx)),
                        WindowKind::Normal,
                    ),
                    None => (WindowBounds::Fullscreen(display.bounds()), WindowKind::PopUp),
                };
                let options = WindowOptions {
                    window_bounds: Some(bounds),
                    display_id: Some(display.id()),
                    titlebar: None,
                    kind,
                    ..Default::default()
                };
                let config = config.clone();
                let background = background(&config);
                let minimal = background_only || index > 0;
                cx.open_window(options, move |window, cx| {
                    window.activate_window();
                    cx.new(|cx| ReminderView::new(config, minimal, background, cx))
                })
                .detach_and_log_err(cx);
            }
            cx.activate(true);
        });
    Ok(())
}
