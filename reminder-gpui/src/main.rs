//! `blink-eye-reminder`: the break screens, rendered natively with GPUI.
//!
//! ```text
//! blink-eye-reminder --config '{"backgroundStyle":"galaxy","durationSecs":20}'
//! blink-eye-reminder --style iridescence --timer dial --windowed 1280x720
//! ```

use anyhow::{Context as _, Result, bail};
use blink_eye_reminder::{Config, Options, run};

fn parse_args() -> Result<Options> {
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
    Ok(Options { config, windowed, minimal })
}

fn main() -> Result<()> {
    run(parse_args()?)
}
