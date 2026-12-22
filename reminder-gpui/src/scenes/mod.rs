//! Animated reminder backgrounds. Each module is a port of the frame loop in the
//! matching `src/components/backgrounds/react-bits/*.tsx`; the props come from
//! the matching `src/reminder-*.tsx` entry.

mod floating_lines;
mod galaxy;
mod iridescence;

use std::sync::Arc;

use anyhow::Result;

use crate::gfx::{Gpu, Texture};

/// Pointer state in logical pixels, measured from the window's top-left.
#[derive(Default)]
pub struct Input {
    pub width: f32,
    pub height: f32,
    pub scale: f32,
    pub pointer: Option<(f32, f32)>,
    /// Pointer-down positions since the previous frame.
    pub presses: Vec<(f32, f32)>,
}

pub trait Scene {
    /// Device pixel ratio of the scene's canvas (the component's `dpr` prop).
    fn pixel_ratio(&self, window_scale: f32) -> f32;
    /// Advances by `dt` seconds and draws one frame.
    fn frame(&mut self, gpu: &Gpu, target: &Texture, dt: f32, input: &Input);
}

/// Returns `None` for the plain `default` style, or a style not ported yet.
pub fn create(style: &str, gpu: &Arc<Gpu>, dark: bool) -> Result<Option<Box<dyn Scene>>> {
    Ok(match style {
        "iridescence" => Some(Box::new(iridescence::Iridescence::new(gpu, dark)?)),
        "galaxy" => Some(Box::new(galaxy::Galaxy::new(gpu, dark)?)),
        "floatinglines" => Some(Box::new(floating_lines::FloatingLines::new(gpu, dark)?)),
        _ => None,
    })
}

fn hex(color: u32) -> [f32; 3] {
    [16, 8, 0].map(|shift| ((color >> shift) & 255) as f32 / 255.)
}
