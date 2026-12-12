//! The picture in the scan window: the sheet drawn straight and turned, with the outline traced
//! on it over it, the holes taken out grey, the outline's box with its width and height, its
//! points, its circles with their diameters, and the handles of the point chosen.

use crate::theme::ACCENT;
use cnc_vision::outline::{Edge, Outline};
use cnc_vision::Mm;
use egui::{Color32, Pos2, Rect, Stroke};

/// The picture `tex`, filling `shown` (`k` screen points to a mm, its top left at sheet mm `lo`),
/// turned by `degrees` (clockwise) about sheet mm `about`; the caller's painter clips what sticks out.
pub(super) fn paint_turned(painter: &egui::Painter, tex: egui::TextureId, shown: Rect, k: f32, about: Mm, lo: Mm, degrees: f64) {
    let c = Pos2::new(shown.left() + (about[0] - lo[0]) as f32 * k, shown.top() + (about[1] - lo[1]) as f32 * k);
    let (s, co) = (degrees.to_radians() as f32).sin_cos();
    let at = |p: Pos2| Pos2::new(c.x + (p.x - c.x) * co - (p.y - c.y) * s, c.y + (p.x - c.x) * s + (p.y - c.y) * co);
    let mut mesh = egui::Mesh::with_texture(tex);
    for (corner, uv) in [(shown.left_top(), (0.0, 0.0)), (shown.right_top(), (1.0, 0.0)), (shown.right_bottom(), (1.0, 1.0)), (shown.left_bottom(), (0.0, 1.0))] {
        mesh.vertices.push(egui::epaint::Vertex { pos: at(corner), uv: Pos2::new(uv.0, uv.1), color: Color32::WHITE });
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(mesh);
}

/// The outline `o` (sheet mm, turned with the picture) over the picture, and the holes taken out
/// of it (`out`) grey.
pub(super) fn paint_outline(painter: &egui::Painter, o: &Outline, to_screen: &dyn Fn(Mm) -> Pos2, out: &[&[Mm]]) {
    let line = Stroke::new(2.0_f32, ACCENT);
    let ring = |r: &[Mm]| r.iter().map(|p| to_screen(*p)).collect::<Vec<_>>();
    painter.add(egui::Shape::closed_line(ring(&o.outer), line));
    for h in &o.holes {
        painter.add(egui::Shape::closed_line(ring(h), line));
    }
    for h in out {
        // WHY as thick as the outline, only grey: at a glance it is plainly not part of the
        // shape any more, and as plainly still there to be clicked back in
        painter.add(egui::Shape::closed_line(ring(h), Stroke::new(2.0_f32, Color32::from_gray(150))));
    }
    // the box and its sizes
    let (lo, hi) = o.bounds();
    let [w, h] = o.size();
    let (a, b) = (to_screen(lo), to_screen(hi));
    painter.rect_stroke(Rect::from_two_pos(a, b), 0.0, Stroke::new(1.0_f32, crate::theme::error()));
    let font = egui::FontId::proportional(13.0);
    let tag = |at: Pos2, align: egui::Align2, text: String| {
        let galley = painter.layout_no_wrap(text, font.clone(), Color32::WHITE);
        let r = align.anchor_size(at, galley.size());
        painter.rect_filled(r.expand(3.0), 3.0, Color32::from_black_alpha(170));
        painter.galley(r.min, galley, Color32::WHITE);
    };
    tag(Pos2::new((a.x + b.x) / 2.0, a.y.min(b.y) - 6.0), egui::Align2::CENTER_BOTTOM, shape_edit::units::len(w as f64));
    tag(Pos2::new(a.x.max(b.x) + 6.0, (a.y + b.y) / 2.0), egui::Align2::LEFT_CENTER, shape_edit::units::len(h as f64));
}

/// The points of the outline's paths: a small dot each.
pub(super) fn paint_joints(painter: &egui::Painter, joints: &[Mm], to_screen: &dyn Fn(Mm) -> Pos2) {
    for p in joints {
        let at = to_screen(*p);
        painter.circle(at, 3.0, ACCENT, Stroke::new(1.0_f32, Color32::from_black_alpha(160)));
    }
}

/// The edges that are circles (sheet mm): a cross at the centre and the diameter beside it.
// WHY marked: so that it is seen before the import that the edge goes into the drawing as a circle
pub(super) fn paint_circles(painter: &egui::Painter, circles: &[(Mm, f64)], to_screen: &dyn Fn(Mm) -> Pos2) {
    let line = Stroke::new(1.5_f32, ACCENT);
    for (centre, radius) in circles {
        let at = to_screen(*centre);
        let d = 5.0;
        painter.line_segment([at - egui::vec2(d, 0.0), at + egui::vec2(d, 0.0)], line);
        painter.line_segment([at - egui::vec2(0.0, d), at + egui::vec2(0.0, d)], line);
        let text = format!("⌀ {}", shape_edit::units::len(2.0 * radius));
        let galley = painter.layout_no_wrap(text, egui::FontId::proportional(12.0), Color32::WHITE);
        let r = egui::Align2::LEFT_TOP.anchor_size(at + egui::vec2(6.0, 4.0), galley.size());
        painter.rect_filled(r.expand(2.0), 3.0, Color32::from_black_alpha(170));
        painter.galley(r.min, galley, Color32::WHITE);
    }
}

/// The point chosen `node` (sheet mm) ringed, and its `handles`, each a line from it to a square.
pub(super) fn paint_chosen(painter: &egui::Painter, node: Mm, handles: &[Mm], to_screen: &dyn Fn(Mm) -> Pos2) {
    let at = to_screen(node);
    let dark = Stroke::new(3.0_f32, Color32::from_black_alpha(140));
    let light = Stroke::new(1.5_f32, Color32::WHITE);
    for h in handles {
        let q = to_screen(*h);
        painter.line_segment([at, q], dark);
        painter.line_segment([at, q], light);
        let square = Rect::from_center_size(q, egui::vec2(7.0, 7.0));
        painter.rect_filled(square, 0.0, Color32::WHITE);
        painter.rect_stroke(square, 0.0, Stroke::new(1.0_f32, Color32::from_black_alpha(200)));
    }
    painter.circle_stroke(at, 5.0, dark);
    painter.circle_stroke(at, 5.0, light);
}

/// What the mouse buttons would do where the pointer is (on the still only).
// WHY a button for each: left sets an edge straight, right takes a hole out (or back), so both
// can be had at a hole's straight edge, and neither is done by a click meant for the other
pub(super) struct Aim {
    /// Left: turn the picture so that this edge (sheet mm, as shown) lies level (`true`) or upright.
    pub edge: Option<(Edge, bool)>,
    /// Right: take this hole out, or back in when it is out already (`true`).
    pub hole: Option<(Vec<Mm>, bool)>,
    /// A point of a path: dragged, moved; clicked, chosen; double-clicked, a corner or a Bezier
    /// point; right, before the hole: taken out.
    pub joint: Option<Mm>,
    /// A handle of the point chosen: dragged, it bends the path there.
    pub handle: Option<Mm>,
    /// Whether the point is a Bezier point (else a corner).
    pub bezier: bool,
}

impl Aim {
    /// Of the edge `edge`: level or upright, whichever it is nearer.
    pub(super) fn level(edge: &Edge) -> bool {
        edge.degrees.abs() < 45.0
    }

    /// How far the picture is to be turned for the edge to lie level or upright (degrees).
    pub(super) fn correction(edge: &Edge) -> f64 {
        -(edge.degrees - 90.0 * (edge.degrees / 90.0).round())
    }

    /// What the pointer turns into: the way the edge will lie, else a hand on a hole.
    pub(super) fn cursor(&self) -> egui::CursorIcon {
        match (&self.edge, &self.hole) {
            _ if self.joint.is_some() || self.handle.is_some() => egui::CursorIcon::Grab,
            (Some((_, true)), _) => egui::CursorIcon::ResizeHorizontal,
            (Some((_, false)), _) => egui::CursorIcon::ResizeVertical,
            _ => egui::CursorIcon::PointingHand,
        }
    }

    /// What each button does, in words beside the pointer, a line each.
    pub(super) fn hint(&self) -> String {
        let mut lines = Vec::new();
        if let Some((edge, level)) = &self.edge {
            // WHY a word when it lies so already: a click would do next to nothing, and the
            // person sees that the edge is right
            let what = match (Aim::correction(edge).abs() < 0.05, level) {
                (true, true) => t!("Kante liegt waagerecht"),
                (true, false) => t!("Kante liegt senkrecht"),
                (false, true) => t!("Kante waagerecht ausrichten"),
                (false, false) => t!("Kante senkrecht ausrichten"),
            };
            lines.push(t!("Linksklick: %{what}", what = what));
        }
        if self.handle.is_some() {
            lines.push(t!("Ziehen: Griff verschieben"));
        } else if self.joint.is_some() {
            lines.push(t!("Ziehen: Punkt verschieben"));
            lines.push(if self.bezier { t!("Doppelklick: Eckpunkt") } else { t!("Doppelklick: Bezier-Punkt") });
            lines.push(t!("Rechtsklick: %{what}", what = t!("Punkt entfernen")));
        } else if let Some((_, out)) = &self.hole {
            let what = if *out { t!("Loch wieder aufnehmen") } else { t!("Loch herausnehmen") };
            lines.push(t!("Rechtsklick: %{what}", what = what));
        }
        lines.join("\n")
    }
}

/// `aim` over the picture: the hole and the edge drawn thick (the edge over it), and beside the
/// pointer `at` what each button does.
pub(super) fn paint_aim(painter: &egui::Painter, aim: &Aim, to_screen: &dyn Fn(Mm) -> Pos2, at: Pos2) {
    let under = Stroke::new(7.0_f32, Color32::from_black_alpha(140));
    let over = Stroke::new(4.0_f32, Color32::WHITE);
    if let (Some((ring, _)), None, None) = (&aim.hole, &aim.joint, &aim.handle) {
        // the hole lighter, so that an edge of it drawn over it still stands out
        let pts: Vec<Pos2> = ring.iter().map(|p| to_screen(*p)).collect();
        painter.add(egui::Shape::closed_line(pts.clone(), Stroke::new(6.0_f32, Color32::from_black_alpha(110))));
        painter.add(egui::Shape::closed_line(pts, Stroke::new(3.0_f32, Color32::from_white_alpha(170))));
    }
    if let Some((edge, _)) = &aim.edge {
        let (a, b) = (to_screen(edge.from), to_screen(edge.to));
        painter.line_segment([a, b], under);
        painter.line_segment([a, b], over);
    }
    if let Some(p) = aim.handle.or(aim.joint) {
        let at = to_screen(p);
        painter.circle_stroke(at, 7.0, Stroke::new(4.0_f32, Color32::from_black_alpha(140)));
        painter.circle_stroke(at, 7.0, Stroke::new(2.0_f32, Color32::WHITE));
    }
    let galley = painter.layout_no_wrap(aim.hint(), egui::FontId::proportional(13.0), Color32::WHITE);
    let r = egui::Align2::LEFT_TOP.anchor_size(at + egui::vec2(16.0, 18.0), galley.size());
    painter.rect_filled(r.expand(3.0), 3.0, Color32::from_black_alpha(190));
    painter.galley(r.min, galley, Color32::WHITE);
}

/// `texture` showing `image` as picture number `number`: made once, set anew only for a new number.
pub(super) fn texture(ctx: &egui::Context, texture: &mut Option<(egui::TextureHandle, u64)>, name: &str, number: u64, image: impl FnOnce() -> egui::ColorImage) -> egui::TextureId {
    match texture {
        Some((tex, shown)) if *shown != number => {
            tex.set(image(), egui::TextureOptions::LINEAR);
            *shown = number;
        }
        Some(_) => {}
        None => *texture = Some((ctx.load_texture(name, image(), egui::TextureOptions::LINEAR), number)),
    }
    texture.as_ref().map(|(t, _)| t.id()).unwrap_or_default()
}

/// The largest rectangle of the proportions `size` in the middle of `room`, and its scale.
pub(super) fn fit(room: Rect, size: [f32; 2]) -> (Rect, f32) {
    let k = (room.width() / size[0]).min(room.height() / size[1]);
    (Rect::from_center_size(room.center(), egui::vec2(size[0] * k, size[1] * k)), k)
}

/// How far the picture is zoomed in at most.
const MOST: f32 = 40.0;

/// How the picture is zoomed and moved in its room, as in the drawing: zoomed toward the pointer,
/// moved by dragging. At 1 it is fitted ([`fit`]) and does not move; zoomed in, it is moved only so
/// far that it still fills the room it fitted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct View {
    pub zoom: f32,
    /// Where the picture's middle is from the room's middle (points).
    pub shift: egui::Vec2,
}

impl Default for View {
    fn default() -> Self {
        View { zoom: 1.0, shift: egui::Vec2::ZERO }
    }
}

impl View {
    /// Whether the whole picture is in view, as fitted.
    pub fn whole(&self) -> bool {
        *self == View::default()
    }

    /// The picture fitted as `fitted` (with `k` points to a mm), as this view shows it.
    pub fn apply(&self, fitted: Rect, k: f32) -> (Rect, f32) {
        (Rect::from_center_size(fitted.center() + self.shift, fitted.size() * self.zoom), k * self.zoom)
    }

    /// Zoomed by `factor`, the point of the picture under `at` (screen) staying there.
    pub fn zoomed(self, factor: f32, at: Pos2, fitted: Rect) -> View {
        let zoom = (self.zoom * factor).clamp(1.0, MOST);
        let middle = fitted.center() + self.shift;
        let middle = at + (middle - at) * (zoom / self.zoom);
        View { zoom, shift: middle - fitted.center() }.kept_in(fitted)
    }

    /// Moved by `by` (points).
    pub fn moved(self, by: egui::Vec2, fitted: Rect) -> View {
        View { shift: self.shift + by, ..self }.kept_in(fitted)
    }

    /// No edge of the picture comes inside the room it fitted.
    fn kept_in(self, fitted: Rect) -> View {
        let room = fitted.size() * (self.zoom - 1.0) / 2.0;
        View { shift: egui::vec2(self.shift.x.clamp(-room.x, room.x), self.shift.y.clamp(-room.y, room.y)), ..self }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zooming_keeps_the_point_under_the_pointer_and_the_picture_fills_its_room() {
        let fitted = Rect::from_min_size(Pos2::new(100.0, 50.0), egui::vec2(400.0, 300.0));
        let at = Pos2::new(200.0, 100.0);
        let view = View::default().zoomed(4.0, at, fitted);
        let (shown, k) = view.apply(fitted, 2.0);
        assert_eq!(k, 8.0);
        // the point under the pointer: a quarter across, a sixth down the fitted picture
        let under = |r: Rect| ((at.x - r.left()) / r.width(), (at.y - r.top()) / r.height());
        let (a, b) = (under(fitted), under(shown));
        assert!((a.0 - b.0).abs() < 1e-5 && (a.1 - b.1).abs() < 1e-5, "{a:?} {b:?}");
        // dragged far away, it still covers the room
        let far = view.moved(egui::vec2(5000.0, -5000.0), fitted).apply(fitted, 2.0).0;
        assert!(far.contains_rect(fitted), "{far:?}");
        // zoomed out past fitted, it is fitted again and still
        let back = view.zoomed(0.01, at, fitted);
        assert!(back.whole(), "{back:?}");
        assert!(View::default().moved(egui::vec2(30.0, 0.0), fitted).whole(), "fitted, it does not move");
    }
}
