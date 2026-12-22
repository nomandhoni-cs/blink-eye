//! The `:root` and `.dark` tokens from `src/index.css`, converted from OKLCH.

use gpui_kit::{Hsla, Rgba};

#[derive(Clone, Copy)]
pub struct Theme {
    pub dark: bool,
    pub background: Hsla,
    pub foreground: Hsla,
    pub primary: Hsla,
    pub muted: Hsla,
    pub secondary: Hsla,
    pub secondary_foreground: Hsla,
    pub border: Hsla,
}

impl Theme {
    pub fn new(dark: bool) -> Self {
        if dark {
            Self {
                dark,
                background: oklch(0.148, 0.004, 228.8),
                foreground: oklch(0.987, 0.002, 197.1),
                primary: oklch(0.444, 0.177, 26.899),
                muted: oklch(0.275, 0.011, 216.9),
                secondary: oklch(0.274, 0.006, 286.033),
                secondary_foreground: oklch(0.985, 0., 0.),
                border: oklch(1., 0., 0.).opacity(0.1),
            }
        } else {
            Self {
                dark,
                background: oklch(1., 0., 0.),
                foreground: oklch(0.148, 0.004, 228.8),
                primary: oklch(0.505, 0.213, 27.518),
                muted: oklch(0.963, 0.002, 197.1),
                secondary: oklch(0.967, 0.001, 286.375),
                secondary_foreground: oklch(0.21, 0.006, 285.885),
                border: oklch(0.925, 0.005, 214.3),
            }
        }
    }

    /// `text-black dark:text-white`.
    pub fn ink(&self) -> Hsla {
        if self.dark { gpui_kit::white() } else { gpui_kit::black() }
    }
}

pub fn oklch(l: f32, c: f32, h: f32) -> Hsla {
    let [r, g, b] = oklch_to_srgb(l, c, h);
    Rgba { r, g, b, a: 1. }.into()
}

fn oklch_to_srgb(l: f32, c: f32, h: f32) -> [f32; 3] {
    let (a, b) = (c * h.to_radians().cos(), c * h.to_radians().sin());
    let lc = (l + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let mc = (l - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let sc = (l - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    [
        4.076_741_7 * lc - 3.307_711_6 * mc + 0.230_969_93 * sc,
        -1.268_438 * lc + 2.609_757_4 * mc - 0.341_319_4 * sc,
        -0.004_196_086 * lc - 0.703_418_6 * mc + 1.707_614_7 * sc,
    ]
    .map(|v| {
        let v = v.clamp(0., 1.);
        if v <= 0.003_130_8 { 12.92 * v } else { 1.055 * v.powf(1. / 2.4) - 0.055 }
    })
}
