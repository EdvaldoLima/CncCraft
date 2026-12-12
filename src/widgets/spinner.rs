//! A number field with ▲ and ▼ beside it, as a number field in a browser: the two buttons, and ↑
//! and ↓ while the field is being typed in, step the value by one step (with ⇧ by ten). Dragged
//! or typed, it is the drag field it always was.
//!
//! ```ignore
//! ui.add(Spinner::new(&mut spacing, -50.0..=200.0, 1.0).max_decimals(1).suffix(" %")).tip(&tip);
//! ```

use egui::{Key, Modifiers, Response, Sense, Vec2};
use std::ops::RangeInclusive;

/// How many steps a press with ⇧ takes at once.
const BIG: f64 = 10.0;
/// How wide the column of ▲ and ▼ is (points).
const ARROWS: f32 = 14.0;

pub struct Spinner<'a> {
    value: &'a mut f64,
    range: RangeInclusive<f64>,
    step: f64,
    decimals: usize,
    suffix: String,
}

impl<'a> Spinner<'a> {
    /// A field for `value` within `range`, a press of ▲ ▼ ↑ ↓ changing it by `step`.
    pub fn new(value: &'a mut f64, range: RangeInclusive<f64>, step: f64) -> Self {
        Spinner { value, range, step, decimals: 0, suffix: String::new() }
    }

    /// At most `n` decimals, shown and kept.
    pub fn max_decimals(mut self, n: usize) -> Self {
        self.decimals = n;
        self
    }

    /// The unit shown after the number, such as " %".
    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = suffix.into();
        self
    }
}

impl egui::Widget for Spinner<'_> {
    fn ui(self, ui: &mut egui::Ui) -> Response {
        let Spinner { value, range, step, decimals, suffix } = self;
        ui.horizontal(|ui| {
            let gap = 2.0;
            ui.spacing_mut().item_spacing.x = gap;
            // the field's own id: the next widget added is the field
            let id = ui.next_auto_id();
            let typed_in = ui.memory(|m| m.has_focus(id));
            // the field takes the width there is, but for the arrows
            let slot = (ui.spacing().interact_size.x - ARROWS - gap).max(ARROWS * 3.0);
            // WHY narrower while typed in: egui's field then puts its margin around that width, and
            // the arrows would move aside each time it is clicked
            ui.spacing_mut().interact_size.x = if typed_in { slot - 2.0 * ui.spacing().button_padding.x } else { slot };
            let mut steps = 0.0;
            // WHY ↑ and ↓ taken here and not left to egui's field: it steps only without ⇧, by its
            // drag speed, and leaves the value beyond the range until the next frame
            if typed_in {
                steps = ui.input_mut(|i| {
                    // ⇧ first: a press of ↑ with no ⇧ asked for would take one with ⇧ as well
                    let big = i.count_and_consume_key(Modifiers::SHIFT, Key::ArrowUp) as f64 - i.count_and_consume_key(Modifiers::SHIFT, Key::ArrowDown) as f64;
                    let one = i.count_and_consume_key(Modifiers::NONE, Key::ArrowUp) as f64 - i.count_and_consume_key(Modifiers::NONE, Key::ArrowDown) as f64;
                    big * BIG + one
                });
            }
            if steps != 0.0 {
                *value = stepped(*value, steps * step, &range, decimals);
                forget_typed(ui, id);
            }
            let mut response = ui.add(egui::DragValue::new(&mut *value).speed(step).range(range.clone()).max_decimals(decimals).suffix(suffix));
            debug_assert_eq!(response.id, id, "the keys are read for the field that is drawn");
            let h = response.rect.height();
            let (rect, _) = ui.allocate_exact_size(Vec2::new(ARROWS, h), Sense::hover());
            let (top, bottom) = rect.split_top_bottom_at_fraction(0.5);
            for (half, up) in [(top, true), (bottom, false)] {
                let can = if up { *value < *range.end() } else { *value > *range.start() };
                let button = ui.interact(half, id.with(up), if can { Sense::click() } else { Sense::hover() });
                paint_arrow(ui, &button, up, can);
                if can && button.clicked() {
                    *value = stepped(*value, if up { step } else { -step }, &range, decimals);
                    // a click there ends typing in the field: what was typed is already taken
                    forget_typed(ui, id);
                    steps += 1.0;
                }
                response = response.union(button);
            }
            if steps != 0.0 {
                response.mark_changed();
            }
            response
        })
        .inner
    }
}

/// `value` moved by `by`, kept to `decimals` decimals and within `range`.
fn stepped(value: f64, by: f64, range: &RangeInclusive<f64>, decimals: usize) -> f64 {
    let k = 10f64.powi(decimals as i32);
    (((value + by) * k).round() / k).clamp(*range.start(), *range.end())
}

/// Lets the field show its value anew.
// WHY: while typed in, egui's field keeps the text typed so far and shows that; changed under
// it, the field would show, and on leaving write back, the number from before
fn forget_typed(ui: &egui::Ui, id: egui::Id) {
    ui.data_mut(|d| d.remove::<String>(id));
}

/// ▲ or ▼ in its half of the column, lit when the pointer is on it, faint where the value can
/// go no further.
fn paint_arrow(ui: &egui::Ui, button: &Response, up: bool, can: bool) {
    let visuals = ui.visuals();
    let rect = button.rect;
    if can && button.hovered() {
        ui.painter().rect_filled(rect.shrink(0.5), 2.0, visuals.widgets.hovered.weak_bg_fill);
    }
    let colour = if !can || !ui.is_enabled() { visuals.weak_text_color() } else if button.hovered() { visuals.strong_text_color() } else { visuals.text_color() };
    let c = rect.center();
    let (w, h) = (4.0, 3.0);
    let (tip, base) = if up { (c.y - h / 2.0, c.y + h / 2.0) } else { (c.y + h / 2.0, c.y - h / 2.0) };
    let points = vec![egui::pos2(c.x, tip), egui::pos2(c.x + w, base), egui::pos2(c.x - w, base)];
    ui.painter().add(egui::Shape::convex_polygon(points, colour, egui::Stroke::NONE));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Draws a spinner for `value` (-50 … 200, step 1, one decimal) with `events`, and gives
    /// where its field and its arrows are.
    fn frame(ctx: &egui::Context, value: &mut f64, events: Vec<egui::Event>) -> egui::Rect {
        let input = egui::RawInput { events, screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0))), ..Default::default() };
        let mut rect = egui::Rect::NOTHING;
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.spacing_mut().interact_size.x = 160.0;
                rect = ui.add(Spinner::new(value, -50.0..=200.0, 1.0).max_decimals(1).suffix(" %")).rect;
            });
        });
        rect
    }

    fn click(at: egui::Pos2) -> Vec<egui::Event> {
        let button = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
        vec![egui::Event::PointerMoved(at), button(true), button(false)]
    }

    fn key(key: Key, modifiers: Modifiers) -> Vec<egui::Event> {
        vec![egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }]
    }

    #[test]
    fn the_arrows_and_the_keys_step_the_value_and_stop_at_its_ends() {
        let ctx = egui::Context::default();
        let mut v = 68.5;
        let rect = frame(&ctx, &mut v, vec![]);
        let (up, down) = (egui::pos2(rect.right() - ARROWS / 2.0, rect.top() + 3.0), egui::pos2(rect.right() - ARROWS / 2.0, rect.bottom() - 3.0));
        frame(&ctx, &mut v, click(up));
        assert_eq!(v, 69.5, "▲ adds a step");
        frame(&ctx, &mut v, click(down));
        frame(&ctx, &mut v, click(down));
        assert_eq!(v, 67.5, "▼ takes one off");

        // a click in the field lets it be typed in; then ↑ and ↓ step, with ⇧ by ten
        frame(&ctx, &mut v, click(egui::pos2(rect.left() + 20.0, rect.center().y)));
        frame(&ctx, &mut v, vec![]);
        frame(&ctx, &mut v, key(Key::ArrowUp, Modifiers::NONE));
        assert_eq!(v, 68.5, "↑ adds a step");
        frame(&ctx, &mut v, key(Key::ArrowUp, Modifiers::SHIFT));
        assert_eq!(v, 78.5, "⇧↑ adds ten");
        frame(&ctx, &mut v, key(Key::ArrowDown, Modifiers::NONE));
        frame(&ctx, &mut v, key(Key::ArrowDown, Modifiers::SHIFT));
        assert_eq!(v, 67.5, "↓ and ⇧↓ take one and ten off");
        for _ in 0..20 {
            frame(&ctx, &mut v, key(Key::ArrowUp, Modifiers::SHIFT));
        }
        assert_eq!(v, 200.0, "it stops at the top of its range");

        // leaving the field keeps the value stepped to, not the number shown when typing began
        frame(&ctx, &mut v, click(down));
        frame(&ctx, &mut v, vec![]);
        assert_eq!(v, 199.0, "▼ after the keys steps on from where they left it");
        for _ in 0..300 {
            frame(&ctx, &mut v, click(down));
        }
        assert_eq!(v, -50.0, "and at the bottom ▼ takes nothing more off");
    }

    #[test]
    fn a_step_keeps_the_decimals_asked_for() {
        assert_eq!(stepped(0.1, 0.2, &(0.0..=1.0), 1), 0.3);
        assert_eq!(stepped(68.46, 1.0, &(-50.0..=200.0), 1), 69.5);
        assert_eq!(stepped(199.5, 10.0, &(-50.0..=200.0), 1), 200.0);
    }
}
