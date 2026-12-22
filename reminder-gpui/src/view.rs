//! One full-screen reminder window: the animated background and, on the primary
//! monitor, the break overlay.

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use gpui_kit::prelude::*;
use gpui_kit::*;
use smallvec::smallvec;

use crate::{
    config::{Config, Event, Task, emit},
    countdown::Countdown,
    gfx::{self, Gpu, Texture},
    i18n::I18n,
    scenes::{Input, Scene},
    sound,
    theme::Theme,
};

pub struct Background {
    pub gpu: Arc<Gpu>,
    pub scene: Box<dyn Scene>,
    pub target: Option<Texture>,
}

pub struct ReminderView {
    pub config: Config,
    pub theme: Theme,
    pub i18n: I18n,
    pub countdown: Countdown,
    pub tasks: Vec<Task>,
    pub toast: Option<(String, Instant)>,
    /// Secondary monitors show the background only.
    minimal: bool,
    background: Option<Background>,
    image: Option<Arc<RenderImage>>,
    input: Input,
    last_frame: Instant,
    sound_played: bool,
}

impl ReminderView {
    pub fn new(config: Config, minimal: bool, background: Option<Background>, cx: &mut Context<Self>) -> Self {
        let i18n = I18n::new(&config.language);
        let toast = config
            .is_update_available
            .then(|| (i18n.t("reminderOverlay.updateAvailable"), Instant::now()));
        if !minimal {
            // Drive the countdown from a timer: occluded windows stop painting.
            cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor().timer(Duration::from_millis(100)).await;
                    if this.update(cx, |view, cx| view.tick(cx)).is_err() {
                        break;
                    }
                }
            })
            .detach();
        }
        Self {
            theme: Theme::new(config.theme != "light"),
            countdown: Countdown::new(config.duration_secs),
            tasks: config.tasks.clone(),
            i18n,
            toast,
            minimal,
            background,
            image: None,
            input: Input::default(),
            last_frame: Instant::now(),
            sound_played: false,
            config,
        }
    }

    fn tick(&mut self, cx: &mut Context<Self>) {
        if !self.sound_played && self.config.is_premium && !self.countdown.is_loading() && self.countdown.time_left() <= 1 {
            self.sound_played = true;
            if let Some(path) = self.config.sound_path.clone() {
                sound::play(path.into());
            }
        }
        if self.countdown.finished() {
            // Let the chime finish before the process exits.
            if self.sound_played && self.countdown.duration > 0 {
                sound::wait();
            }
            emit(Event::Finished);
            cx.quit();
        }
        cx.notify();
    }

    pub fn skip(&mut self, cx: &mut Context<Self>) {
        emit(Event::Skipped);
        cx.quit();
    }

    pub fn complete_task(&mut self, id: i64, cx: &mut Context<Self>) {
        emit(Event::TaskDone { id });
        self.tasks.retain(|task| task.id != id);
        self.toast = Some((self.i18n.t("todo.completeToast"), Instant::now()));
        cx.notify();
    }

    fn draw_background(&mut self, width: f32, height: f32, window: &mut Window) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_frame).as_secs_f32().clamp(0.0005, 0.05);
        self.last_frame = now;
        let Some(background) = &mut self.background else {
            return;
        };
        self.input.width = width;
        self.input.height = height;
        self.input.scale = window.scale_factor();
        let ratio = background.scene.pixel_ratio(self.input.scale);
        let w = ((width * ratio).round() as u32).max(1);
        let h = ((height * ratio).round() as u32).max(1);
        if background.target.as_ref().is_none_or(|t| (t.width, t.height) != (w, h)) {
            background.target = Some(Texture::target(&background.gpu, w, h));
        }
        let Some(target) = &background.target else {
            return;
        };
        background.scene.frame(&background.gpu, target, dt, &self.input);
        self.input.presses.clear();
        match gfx::read_back(&background.gpu, target) {
            Ok(pixels) => {
                if let Some(buffer) = image::RgbaImage::from_raw(w, h, pixels) {
                    // `RenderImage` expects BGRA, which is what was read back.
                    let next = Arc::new(RenderImage::new(smallvec![image::Frame::new(buffer)]));
                    if let Some(previous) = self.image.replace(next) {
                        let _ = window.drop_image(previous);
                    }
                }
            }
            Err(error) => eprintln!("frame readback failed: {error}"),
        }
    }
}

impl Render for ReminderView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size();
        let (width, height) = (f32::from(viewport.width), f32::from(viewport.height));
        self.draw_background(width, height, window);
        window.request_animation_frame();

        let image = self.image.clone();
        let background = canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                if let Some(image) = image {
                    let _ = window.paint_image(bounds, bounds, Corners::default(), image, 0, false);
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();

        let position = |p: Point<Pixels>| (f32::from(p.x), f32::from(p.y));
        let root = div()
            .id("reminder")
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(self.theme.background)
            .on_mouse_move(cx.listener(move |this, event: &MouseMoveEvent, _, _| {
                this.input.pointer = Some(position(event.position));
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, _| {
                    this.input.presses.push(position(event.position));
                }),
            )
            .on_hover(cx.listener(|this, hovered: &bool, _, _| {
                if !hovered {
                    this.input.pointer = None;
                }
            }))
            .child(background);

        if self.minimal {
            return root;
        }
        root.child(self.render_overlay(width, height, cx))
            .children(self.render_tasks(width, height, cx))
            .children(self.render_toast())
    }
}
