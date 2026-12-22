//! Break timing: a "Ready?" splash, a short hold, then one tick per second.

use std::time::Instant;

/// Overlay shows "Ready?" for 500 ms after its settings load.
const SPLASH: f32 = 0.5;
/// The countdown starts 500 ms after the splash.
const HOLD: f32 = 0.5;

pub struct Countdown {
    pub duration: i64,
    started: Instant,
}

impl Countdown {
    pub fn new(duration: i64) -> Self {
        Self { duration: duration.max(0), started: Instant::now() }
    }

    fn running_for(&self) -> f32 {
        (self.started.elapsed().as_secs_f32() - SPLASH - HOLD).max(0.)
    }

    pub fn is_loading(&self) -> bool {
        self.started.elapsed().as_secs_f32() < SPLASH
    }

    pub fn time_left(&self) -> i64 {
        (self.duration - self.running_for() as i64).max(0)
    }

    /// The value shown one second earlier, once the countdown is moving.
    pub fn previous(&self) -> Option<i64> {
        (self.time_left() < self.duration).then(|| self.time_left() + 1)
    }

    pub fn since_tick(&self) -> f32 {
        self.running_for().fract()
    }

    /// Elapsed share of the break, gliding between ticks.
    pub fn elapsed_fraction(&self) -> f32 {
        if self.duration == 0 {
            return 1.;
        }
        (self.running_for() / self.duration as f32).min(1.)
    }

    pub fn finished(&self) -> bool {
        self.time_left() == 0 && self.started.elapsed().as_secs_f32() >= SPLASH + HOLD
    }
}
