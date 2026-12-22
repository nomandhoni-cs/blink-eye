//! Animated reminder backgrounds. Each module is a port of the frame loop in the
//! matching `src/components/backgrounds/react-bits/*.tsx`; the props come from
//! the matching `src/reminder-*.tsx` entry.

mod acid_squares;
mod antigravity;
mod balatro;
mod ballpit;
mod beams;
mod canvas2d;
mod crt_warp;
mod dark_veil;
mod dither;
mod dot_grid;
mod faulty_terminal;
mod ferrofluid;
mod fields;
mod floating_lines;
mod galaxy;
mod iridescence;
mod particles;

use std::sync::Arc;

use anyhow::Result;

use crate::{
    gfx::{Gpu, Texture},
    theme::Theme,
};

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
    let page = gpui_kit::Rgba::from(Theme::new(dark).background);
    let page = [page.r, page.g, page.b];
    Ok(match style {
        "aurora" => Some(Box::new(fields::Field::aurora(gpu, dark))),
        "gradient" => Some(Box::new(fields::Field::gradient(gpu, page, dark))),
        "beamoflife" => Some(Box::new(beams::BeamOfLife::new(gpu, page))),
        // `bg-white dark:bg-black`.
        "freesprit" => {
            let page = if dark { [0.; 3] } else { [1.; 3] };
            Some(Box::new(beams::FreeSpirit::new(gpu, page)))
        }
        "starry" => Some(Box::new(particles::Starry::new(gpu, page))),
        "meteor" => Some(Box::new(particles::Meteors::new(gpu, page))),
        "particles" => Some(Box::new(particles::Network::new(gpu, page))),
        "canvas" => Some(Box::new(particles::Shapes::new(gpu))),
        "acidsquares" => Some(Box::new(acid_squares::AcidSquares::new(gpu, dark)?)),
        "antigravity" => Some(Box::new(antigravity::Antigravity::new(gpu, dark)?)),
        "ballpit" => Some(Box::new(ballpit::Ballpit::new(gpu, dark)?)),
        "dotgrid" => Some(Box::new(dot_grid::DotGrid::new(gpu, dark)?)),
        "balatro" => Some(Box::new(balatro::Balatro::new(gpu, dark)?)),
        "crtwarp" => Some(Box::new(crt_warp::CrtWarp::new(gpu, dark)?)),
        "darkveil" => Some(Box::new(dark_veil::DarkVeil::new(gpu, dark)?)),
        "faultyterminal" => Some(Box::new(faulty_terminal::FaultyTerminal::new(gpu, dark)?)),
        "ferrofluid" => Some(Box::new(ferrofluid::Ferrofluid::new(gpu, dark)?)),
        "dither" => Some(Box::new(dither::Dither::new(gpu, dark)?)),
        "iridescence" => Some(Box::new(iridescence::Iridescence::new(gpu, dark)?)),
        "galaxy" => Some(Box::new(galaxy::Galaxy::new(gpu, dark)?)),
        "floatinglines" => Some(Box::new(floating_lines::FloatingLines::new(gpu, dark)?)),
        _ => None,
    })
}

fn hex(color: u32) -> [f32; 3] {
    [16, 8, 0].map(|shift| ((color >> shift) & 255) as f32 / 255.)
}

/// Every style that draws something.
#[cfg(test)]
const STYLES: &[&str] = &[
    "aurora",
    "gradient",
    "beamoflife",
    "freesprit",
    "starry",
    "meteor",
    "particles",
    "canvas",
    "iridescence",
    "galaxy",
    "floatinglines",
    "darkveil",
    "dither",
    "balatro",
    "crtwarp",
    "faultyterminal",
    "ferrofluid",
    "dotgrid",
    "antigravity",
    "ballpit",
    "acidsquares",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx;

    #[test]
    fn every_scene_draws_a_frame() {
        let gpu = Gpu::new().expect("GPU");
        for style in STYLES {
            for dark in [true, false] {
                let scope = gpu.device.push_error_scope(wgpu::ErrorFilter::Validation);
                let mut scene = create(style, &gpu, dark).unwrap().expect(style);
                let target = Texture::target(&gpu, 320, 180);
                let mut input = Input {
                    width: 320.,
                    height: 180.,
                    scale: 1.,
                    ..Default::default()
                };
                for step in 0..3 {
                    input.pointer = Some((40. + step as f32 * 30., 60.));
                    input.presses = vec![(100., 100.)];
                    scene.frame(&gpu, &target, 0.05, &input);
                }
                gfx::read_back(&gpu, &target).unwrap();
                let error = pollster::block_on(scope.pop());
                assert!(error.is_none(), "{style}: {}", error.unwrap());
            }
        }
    }
}
