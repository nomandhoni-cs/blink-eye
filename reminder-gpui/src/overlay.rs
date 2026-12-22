//! Port of `ReminderOverlay.tsx`, `CountdownNumerals.tsx` and
//! `TodayTodoTasks.tsx`.

use chrono::Local;
use gpui_kit::component::Icon;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::{layout, paint, view::ReminderView};

const SANS: &str = "Geist";
const HEADING: &str = "Outfit";
const DIGITS: &str = "Quicksand";

fn icon(name: &str, size: f32, color: Hsla) -> Icon {
    Icon::empty()
        .path(SharedString::from(format!("icons/{name}.svg")))
        .size(px(size))
        .text_color(color)
}

/// CSS `cubic-bezier(0.2, 0.8, 0.2, 1)`.
fn ease_out(t: f32) -> f32 {
    let bezier = |u: f32, a: f32, b: f32| {
        let v = 1. - u;
        3. * v * v * u * a + 3. * v * u * u * b + u * u * u
    };
    let (mut low, mut high) = (0., 1.);
    for _ in 0..20 {
        let mid = (low + high) / 2.;
        if bezier(mid, 0.2, 0.2) < t { low = mid } else { high = mid }
    }
    bezier(low, 0.8, 1.)
}

/// Rolling tabular digits. `since_tick` is the time since `value` appeared.
fn numerals(value: &str, previous: Option<&str>, size: f32, since_tick: f32, color: Hsla) -> Div {
    let progress = ease_out((since_tick / 0.5).clamp(0., 1.));
    let offset = previous.map(|p| value.len() as isize - p.len() as isize).unwrap_or(0);
    let glyph = move |c: char, shift: f32, opacity: f32, width: f32| {
        div()
            .absolute()
            .top(px(shift * size))
            .left(px(-0.1 * size))
            .w(px((width + 0.2) * size))
            .flex()
            .justify_center()
            .text_color(color.opacity(color.a * opacity))
            .child(c.to_string())
    };
    div()
        .flex()
        .flex_none()
        .font_family(DIGITS)
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(size))
        .line_height(px(size))
        .children(value.chars().enumerate().map(|(i, c)| {
            // Tabular digit advance, tightened like `.countdown-digit`.
            let width = if c == ':' { 0.24 } else { 0.54 };
            let before = previous.and_then(|p| {
                usize::try_from(i as isize - offset).ok().and_then(|j| p.chars().nth(j))
            });
            let cell = div().relative().w(px(width * size)).h(px(size));
            match before.filter(|b| *b != c) {
                Some(before) if progress < 1. => cell
                    .child(glyph(before, 0.3 * progress, 1. - progress, width))
                    .child(glyph(c, -0.3 * (1. - progress), progress, width)),
                _ => cell.child(glyph(c, 0., 1., width)),
            }
        }))
}

pub fn format_clock(seconds: i64) -> String {
    let seconds = seconds.max(0);
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

impl ReminderView {
    fn dot(&self) -> Div {
        div().size(px(6.)).flex_none().rounded_full().bg(self.theme.ink().opacity(0.4))
    }

    /// Current time and screen-on time, separated by a dot.
    fn status_row(&self, text_size: f32, opacity: f32) -> Div {
        let now = Local::now();
        let time = if self.config.language.starts_with("en") {
            now.format("%I:%M:%S %p")
        } else {
            now.format("%H:%M:%S")
        };
        let screen_time = self
            .i18n
            .t("common.screenOnTime")
            .replace("{{hours}}", &self.config.screen_time_hours.to_string())
            .replace("{{minutes}}", &self.config.screen_time_minutes.to_string());
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_center()
            .gap(px(16.))
            .font_weight(FontWeight::MEDIUM)
            .text_size(px(text_size))
            .line_height(px(28.))
            .text_color(self.theme.foreground.opacity(opacity))
            .child(format!("{} {time}", self.i18n.t("common.currentTime")))
            .child(self.dot())
            .child(screen_time)
    }

    fn message(&self, size: f32) -> Div {
        let text = if self.config.reminder_text.is_empty() {
            self.i18n.t("reminderOverlay.defaultMessage")
        } else {
            self.config.reminder_text.clone()
        };
        div()
            .font_family(HEADING)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(size))
            .line_height(px(size * 1.25))
            .child(text)
    }

    fn can_skip(&self) -> bool {
        !self.config.is_strict_mode && self.config.can_snooze
    }

    fn glass_skip_button(&self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let white = gpui_kit::white();
        let color = self.theme.foreground;
        self.can_skip().then(|| {
            div()
                .id("skip")
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .gap(px(6.))
                .h(px(36.))
                .px(px(14.))
                .rounded_full()
                .border_1()
                .border_color(white.opacity(0.2))
                .bg(white.opacity(0.05))
                .hover(move |s| s.bg(white.opacity(0.1)))
                .shadow_lg()
                .cursor_pointer()
                .opacity(0.9)
                .font_weight(FontWeight::MEDIUM)
                .text_size(px(14.))
                .line_height(px(20.))
                .child(icon("chevrons-right", 20., color))
                .child(self.i18n.t("reminderOverlay.skipThisTime"))
                .on_click(cx.listener(|this, _, _, cx| this.skip(cx)))
        })
    }

    pub fn render_overlay(&mut self, width: f32, height: f32, cx: &mut Context<Self>) -> Div {
        let root = div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .font_family(SANS)
            .text_color(self.theme.foreground);

        if self.countdown.is_loading() {
            let size = layout::splash_size(width, height);
            return root.child(
                div()
                    .font_family(HEADING)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(size))
                    .line_height(px(size * 1.25))
                    .child("Ready?"),
            );
        }

        let ink = self.theme.ink();
        let foreground = self.theme.foreground;
        let left = self.countdown.time_left();
        let previous = self.countdown.previous();
        let since = self.countdown.since_tick();
        let elapsed = self.countdown.elapsed_fraction();
        let fraction = if self.countdown.duration > 0 {
            left as f32 / self.countdown.duration as f32
        } else {
            0.
        };
        let seconds = format!("{left:02}");
        let last_seconds = previous.map(|p| format!("{p:02}"));
        let clock = format_clock(left);
        let last_clock = previous.map(format_clock);
        let message_size = layout::message_size(width, height);

        let timer = match self.config.timer_style.as_str() {
            "bar" => {
                let size = layout::bar_digit_size(width, height, seconds.len());
                let track = (width * 0.6).min(384.);
                root.gap(px(height * 0.06))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .child(
                                div()
                                    .flex()
                                    .items_end()
                                    .child(numerals(&seconds, last_seconds.as_deref(), size, since, foreground))
                                    .child(
                                        div()
                                            .ml(px(size * 0.02))
                                            .mb(px(size * 0.08))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_size(px(size * 0.24))
                                            .line_height(px(size * 0.24))
                                            .text_color(foreground.opacity(0.7))
                                            .child("s"),
                                    ),
                            )
                            .child(
                                div()
                                    .mt(px(8.))
                                    .w(px(track))
                                    .h(px(12.))
                                    .rounded_full()
                                    .bg(self.theme.muted)
                                    .overflow_hidden()
                                    .child(div().h_full().w(px(track * fraction)).rounded_full().bg(self.theme.primary)),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(16.))
                            .child(self.status_row(20., 0.8))
                            .child(
                                self.message(message_size)
                                    .font_weight(FontWeight::MEDIUM)
                                    .max_w(px(768.))
                                    .px(px(16.))
                                    .pb(px(16.))
                                    .text_center(),
                            )
                            .children(self.can_skip().then(|| {
                                div()
                                    .id("skip")
                                    .flex()
                                    .items_center()
                                    .gap(px(8.))
                                    .h(px(36.))
                                    .px(px(24.))
                                    .rounded_full()
                                    .bg(rgb(0xfe4c55))
                                    .hover(|s| s.bg(rgb(0xe9464e)))
                                    .cursor_pointer()
                                    .text_color(gpui_kit::white())
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_size(px(16.))
                                    .line_height(px(24.))
                                    .child(self.i18n.t("reminderOverlay.skipThisTime"))
                                    .child(icon("chevrons-right", 20., gpui_kit::white()))
                                    .on_click(cx.listener(|this, _, _, cx| this.skip(cx)))
                            })),
                    )
            }
            "dial" => {
                let size = layout::dial_digit_size(width, height);
                root.child(paint::dial(width, height, elapsed, ink)).child(
                    div()
                        .relative()
                        .flex()
                        .flex_col()
                        .items_center()
                        .max_w(px(width * 0.8))
                        .child(numerals(&clock, last_clock.as_deref(), size, since, foreground).my(px(-size * 0.1)))
                        .child(self.message(message_size).mt(px(height * 0.04)).max_w(px(width * 0.6)).text_center())
                        .child(self.status_row(18., 0.6).mt(px(height * 0.025)).mb(px(height * 0.035)))
                        .children(self.glass_skip_button(cx)),
                )
            }
            "vertical" => {
                let size = layout::vertical_digit_size(width, height);
                let bar = layout::bar(height, width.min(height));
                let gap = width.min(height) * 0.07;
                let column = (width - 32. - bar.width - gap * 2.) / 2.;
                root.flex_row()
                    .gap(px(gap))
                    .child(
                        div()
                            .w(px(column))
                            .flex()
                            .justify_end()
                            .child(numerals(&clock, last_clock.as_deref(), size, since, foreground)),
                    )
                    .child(paint::bar(bar, elapsed, ink))
                    .child(
                        div().w(px(column)).child(
                            div()
                                .flex()
                                .flex_col()
                                .items_start()
                                .max_w(px(width * 0.34))
                                .child(self.message(message_size))
                                .child(
                                    self.status_row(18., 0.6)
                                        .justify_start()
                                        .mt(px(height * 0.025))
                                        .mb(px(height * 0.035)),
                                )
                                .children(self.glass_skip_button(cx)),
                        ),
                    )
            }
            _ => {
                let size = layout::circle_digit_size(width, height, seconds.len());
                let ring = layout::ring_size(width, height);
                root.p(px(16.))
                    .child(
                        div()
                            .relative()
                            .flex_none()
                            .size(px(ring))
                            .mb(px(height * 0.04))
                            .child(paint::ring(ring, fraction, ink.opacity(0.1), ink))
                            .child(
                                div()
                                    .absolute()
                                    .top_0()
                                    .left_0()
                                    .size_full()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(numerals(&seconds, last_seconds.as_deref(), size, since, foreground)),
                            ),
                    )
                    .child(self.message(message_size).w_full().max_w(px(1536.)).mb(px(24.)).text_center())
                    .child(self.status_row(20., 0.7).mb(px(32.)))
                    .children(self.glass_skip_button(cx))
            }
        };
        timer
    }

    /// Today's tasks card, bottom-right.
    pub fn render_tasks(&mut self, width: f32, height: f32, cx: &mut Context<Self>) -> Option<Div> {
        if self.countdown.is_loading() || self.tasks.is_empty() {
            return None;
        }
        let inset = if self.config.timer_style == "dial" {
            width.min(height) * 0.08
        } else {
            16.
        };
        let theme = self.theme;
        let soft = theme.foreground.opacity(0.8);
        let rows = self.tasks.iter().take(3).map(|task| {
            let id = task.id;
            div()
                .flex()
                .items_center()
                .p(px(8.))
                .rounded(px(8.))
                .bg(theme.background.opacity(0.3))
                .child(
                    div()
                        .id(("done", id as u64))
                        .group("done")
                        .mr(px(8.))
                        .size(px(24.))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .border_1()
                        .border_color(theme.foreground.opacity(0.3))
                        .hover(move |s| s.border_color(theme.primary).bg(theme.primary.opacity(0.2)))
                        .cursor_pointer()
                        .child(
                            div()
                                .opacity(0.)
                                .group_hover("done", |s| s.opacity(1.))
                                .child(icon("check", 14., theme.foreground)),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| this.complete_task(id, cx))),
                )
                .child(div().flex_1().min_w_0().truncate().child(task.title.clone()))
                .children(task.reminder_time.clone().map(|time| {
                    div()
                        .ml(px(4.))
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(px(2.))
                        .text_size(px(10.))
                        .text_color(theme.foreground.opacity(0.5))
                        .child(icon("clock", 12., theme.foreground.opacity(0.5)))
                        .child(time)
                }))
        });
        Some(
            div()
                .absolute()
                .bottom(px(inset))
                .right(px(inset))
                .w(px(320.))
                .p(px(12.))
                .rounded(px(10.))
                .border_1()
                .border_color(theme.border.opacity(theme.border.a * 0.2))
                .bg(theme.background.opacity(0.2))
                .shadow_sm()
                .font_family(SANS)
                .text_size(px(14.))
                .line_height(px(20.))
                .text_color(soft)
                .child(
                    div()
                        .mb(px(8.))
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(icon("calendar-check-2", 20., theme.foreground.opacity(0.7)))
                                .child(self.i18n.t("common.todayTasks")),
                        )
                        .child(
                            div()
                                .px(px(8.))
                                .rounded_full()
                                .bg(theme.secondary)
                                .text_color(theme.secondary_foreground)
                                .text_size(px(12.))
                                .child(self.tasks.len().min(3).to_string()),
                        ),
                )
                .child(div().flex().flex_col().gap(px(8.)).children(rows)),
        )
    }

    pub fn render_toast(&self) -> Option<Div> {
        let (message, shown) = self.toast.as_ref()?;
        (shown.elapsed().as_secs_f32() < 2.5).then(|| {
            div()
                .absolute()
                .bottom(px(24.))
                .right(px(24.))
                .flex()
                .items_center()
                .gap(px(8.))
                .px(px(16.))
                .py(px(12.))
                .rounded(px(10.))
                .border_1()
                .border_color(self.theme.border)
                .bg(self.theme.background)
                .shadow_lg()
                .font_family(SANS)
                .text_size(px(13.))
                .text_color(self.theme.foreground)
                .child(icon(
                    if self.config.is_update_available { "cloud-download" } else { "check" },
                    16.,
                    self.theme.foreground,
                ))
                .child(message.clone())
        })
    }
}
