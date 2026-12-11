//! All icons of the window in one consistent style, after the icon set the person picked:
//! duotone blue. Areas are filled with a soft sky-blue gradient (light on top, deeper below), the
//! outline is a mid blue of one width with rounded corners, secondary parts are white (or dashed
//! when they are only a guide), no other colours. The button around an icon is bare; it gets a
//! light frame under the pointer and a blue tint with a fine edge when chosen.

use super::DrawTool;
use crate::theme::{icon_back, icon_bottom, icon_line, icon_top, ACCENT_DEEP};
use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{Color32, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Vec2};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Every icon, once: its drawing is the file of that name in `icons/` (`draw` in it). This makes
/// the [`Icon`] enum, the modules and the table [`ICONS`], so a new icon is a file and a line here
/// (a drawing tool's icon also needs its [`DrawTool`]). Files that belong together share a prefix;
/// the list below is in those groups and says what each is for.
macro_rules! icons {
    (tools { $($tool:ident: $tool_file:ident,)* } icons { $($(#[$doc:meta])* $icon:ident: $file:ident,)* }) => {
        $(mod $tool_file;)*
        $(mod $file;)*

        #[derive(Clone, Copy, PartialEq)]
        pub(crate) enum Icon {
            Draw(DrawTool),
            $($(#[$doc])* $icon,)*
        }

        const ICONS: &[(Icon, fn(&Pen))] = &[
            $((Icon::Draw(DrawTool::$tool), $tool_file::draw),)*
            $((Icon::$icon, $file::draw),)*
        ];
    };
}

icons! {
    tools {
        // tool_: the pointer tools
        Select: tool_select,
        NodeEdit: tool_node_edit,
        // shape_: drawing a shape
        Polyline: shape_polyline,
        Spline: shape_spline,
        Slot: shape_slot,
        Rect: shape_rect,
        Circle: shape_circle,
        Arc: shape_arc,
        Ellipse: shape_ellipse,
        Polygon: shape_polygon,
        Text: shape_text,
        // vector_: working on the lines of a vector
        Trim: vector_trim,
        Erase: vector_erase,
        Connect: vector_connect,
        Blend: vector_blend,
        FilletOuter: vector_fillet_outer,
        FilletInner: vector_fillet_inner,
        Chamfer: vector_chamfer,
    }
    icons {
        // vector_: working on the lines of a vector
        /// Weld the loose ends of several selected vectors into one shape (distance-based, not a drawn
        /// line like Connect). Only usable with two or more shapes selected.
        Join: vector_join,
        Offset: vector_offset,
        Curves: vector_curves,
        // boolean_: combining shapes
        Union: boolean_union,
        Subtract: boolean_subtract,
        Intersect: boolean_intersect,
        // arrange_: placing, copying and grouping shapes
        Transform: arrange_transform,
        MirrorH: arrange_mirror_h,
        MirrorV: arrange_mirror_v,
        /// A quarter turn about the middle of the object clicked, anticlockwise and clockwise.
        RotateLeft: arrange_rotate_left,
        RotateRight: arrange_rotate_right,
        /// The pattern tool: turn a shape into a rectangular grid of linked copies.
        Array: arrange_array,
        /// The circular pattern: copies of a shape turned round a centre.
        ArrayCircle: arrange_array_circle,
        /// Move the selected shapes so their left, right, top or bottom edges line up.
        AlignLeft: arrange_align_left,
        AlignRight: arrange_align_right,
        AlignTop: arrange_align_top,
        AlignBottom: arrange_align_bottom,
        /// Make the selection one group, and take the outermost group apart (under the boolean operations).
        Group: arrange_group,
        Ungroup: arrange_ungroup,
        // constraint_: relations that hold shapes
        /// The dimension mode: constrain the distance between two points or a point and a line.
        Distance: constraint_distance,
        /// Keep a line level or upright.
        Align: constraint_align,
        /// Keep a point on a line (Coincident).
        OnLine: constraint_on_line,
        /// Keep a line tangent to a circle/arc.
        Tangent: constraint_tangent,
        /// Pin a point where it is (Fix).
        Fix: constraint_fix,
        // snap_: what the pointer snaps to
        /// Snap to the grid crossings (thin grid lines with a snapped point).
        SnapGrid: snap_grid,
        Snap: snap_geometry,
        /// Snap to the centre of another shape/group (two thin rings with a dot).
        SnapCenter: snap_center,
        /// Snap to an equal gap/spacing (two little boxes with a measured gap between).
        SnapGap: snap_gap,
        // decoration_: what is shown around the drawing
        /// Show or hide the grid lines (only a decoration: snapping to them is `SnapGrid`).
        Grid: decoration_grid,
        /// Show or hide the rulers (and, with them, the construction lines).
        Ruler: decoration_ruler,
        /// Show or hide the origin: the axis cross of the sheet and the zero cross of the 3D view.
        Origin: decoration_origin,
        /// Shows or hides the dimension lines (a switch beside grid and magnet).
        Dimensions: decoration_dimensions,
        // view_: the part of the drawing in view
        ZoomFit: view_zoom_fit,
        ZoomSelection: view_zoom_selection,
        // job_: the job and what it is made from
        Job: job_setup,
        /// Opens the variables dialog (an f(x) button next to Job setup).
        Variables: job_variables,
        /// Brings in a drawing from a DXF file (a page marked DXF); next to the shape tools.
        ImportDxf: job_import_dxf,
        /// Brings in a drawing from an SVG file (a page marked SVG).
        ImportSvg: job_import_svg,
        /// Scans an object's outline with the camera (a camera over a sheet with the outline on it).
        ScanOutline: job_scan_outline,
        /// Insert a reference image on the active image layer.
        InsertImage: job_insert_image,
        /// Calibrate the reference image (click two points, enter distance).
        Calibrate: job_calibrate_image,
        // milling_: the milling operations and their settings
        Profile: milling_profile,
        Cutout: milling_cutout,
        Pocket: milling_pocket,
        Drill: milling_drill,
        VCarve: milling_v_carve,
        /// Slot / trace milling strategy.
        Slot: milling_slot,
        /// Slot side: cutter on the line.
        SlotOnLine: milling_slot_on_line,
        /// Slot side: cutter left of the line.
        SlotLeft: milling_slot_left,
        /// Slot side: cutter right of the line.
        SlotRight: milling_slot_right,
        /// Slot cap: outer (cutter reaches endpoint).
        SlotCapOuter: milling_slot_cap_outer,
        /// Slot cap: inner (cutter stops before endpoint).
        SlotCapInner: milling_slot_cap_inner,
        /// Climb milling direction.
        ClimbMilling: milling_climb,
        /// Conventional milling direction.
        ConventionalMilling: milling_conventional,
        /// Pocket clearing: offset rings from inside out.
        ClearOffset: milling_clear_offset,
        /// Pocket clearing: raster lines back and forth.
        ClearRaster: milling_clear_raster,
        /// Pocket clearing: continuous spiral from inside out.
        ClearSpiral: milling_clear_spiral,
    }
}

// list_: symbols in the lists
mod list_eye;
mod list_layers;
// milling_depths: the start and target depth beside their fields
mod milling_depths;
pub(crate) use list_eye::paint_eye;
pub(crate) use milling_depths::{depths_width, paint_depths};
pub(super) use list_layers::paint_layers_symbol;

/// Size of an icon button, and the width of every outline.
const BUTTON: f32 = 38.0;
const LINE: f32 = 1.8;
/// The grey of what an operation starts from, and the pale fill inside it.
const GHOST: Color32 = Color32::from_rgb(0x8e, 0x9f, 0xaf);
const GHOST_FILL: Color32 = Color32::from_rgb(0xe2, 0xe8, 0xef);

/// The colours an icon is drawn with.
#[derive(Clone, Copy)]
pub(crate) struct Colours {
    pub line: Color32,
    pub top: Color32,
    pub bottom: Color32,
    /// The second, plain fill (the white of a part in front).
    pub back: Color32,
}

impl Colours {
    pub fn normal() -> Colours {
        Colours { line: icon_line(), top: icon_top(), bottom: icon_bottom(), back: icon_back() }
    }
}

/// Triangulate a simple polygon (ear clipping), so concave outlines can be filled too.
fn triangulate(pts: &[Pos2]) -> Vec<[usize; 3]> {
    let n = pts.len();
    if n < 3 {
        return vec![];
    }
    let area: f32 = (0..n).map(|i| {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        a.x * b.y - b.x * a.y
    }).sum();
    let mut idx: Vec<usize> = if area >= 0.0 { (0..n).collect() } else { (0..n).rev().collect() };
    let cross = |a: Pos2, b: Pos2, c: Pos2| (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
    let inside = |p: Pos2, a: Pos2, b: Pos2, c: Pos2| cross(a, b, p) >= 0.0 && cross(b, c, p) >= 0.0 && cross(c, a, p) >= 0.0;
    let mut out = vec![];
    let mut guard = 0;
    while idx.len() > 3 && guard < 10_000 {
        guard += 1;
        let m = idx.len();
        let mut clipped = false;
        for i in 0..m {
            let (ia, ib, ic) = (idx[(i + m - 1) % m], idx[i], idx[(i + 1) % m]);
            let (a, b, c) = (pts[ia], pts[ib], pts[ic]);
            if cross(a, b, c) <= 1e-6 {
                continue;
            }
            if idx.iter().any(|&k| k != ia && k != ib && k != ic && inside(pts[k], a, b, c)) {
                continue;
            }
            out.push([ia, ib, ic]);
            idx.remove(i);
            clipped = true;
            break;
        }
        if !clipped {
            // a degenerate outline: fan the rest
            for k in 1..idx.len() - 1 {
                out.push([idx[0], idx[k], idx[k + 1]]);
            }
            return out;
        }
    }
    if idx.len() == 3 {
        out.push([idx[0], idx[1], idx[2]]);
    }
    out
}

/// Fill a polygon with the vertical gradient (light at the top, deeper at the bottom).
pub(super) fn fill_gradient(p: &Painter, pts: &[Pos2], top: Color32, bottom: Color32) {
    let (lo, hi) = pts.iter().fold((f32::MAX, f32::MIN), |(l, h), q| (l.min(q.y), h.max(q.y)));
    let span = (hi - lo).max(0.001);
    let mut mesh = Mesh::default();
    for q in pts {
        let t = (q.y - lo) / span;
        let c = Color32::from_rgb(
            (top.r() as f32 + (bottom.r() as f32 - top.r() as f32) * t) as u8,
            (top.g() as f32 + (bottom.g() as f32 - top.g() as f32) * t) as u8,
            (top.b() as f32 + (bottom.b() as f32 - top.b() as f32) * t) as u8,
        );
        mesh.vertices.push(Vertex { pos: *q, uv: WHITE_UV, color: c });
    }
    for [a, b, c] in triangulate(pts) {
        mesh.indices.extend([a as u32, b as u32, c as u32]);
    }
    p.add(Shape::mesh(mesh));
}


/// The roles of the colours on an operation icon, all taken from the blue of the other icons so
/// that the slabs belong to the set: the top face is the usual gradient, the sides are deeper
/// blues, a cut is a dark blue.
struct Wood {
    top: (Color32, Color32),
    pit: (Color32, Color32),
    left: (Color32, Color32),
    right: (Color32, Color32),
    edge: Color32,
    groove: Color32,
    through: Color32,
    lip: Color32,
}

fn shade(c: Color32, f: f32) -> Color32 {
    Color32::from_rgb((c.r() as f32 * f).min(255.0) as u8, (c.g() as f32 * f).min(255.0) as u8, (c.b() as f32 * f).min(255.0) as u8)
}

/// A slab seen at an angle: `p(u, v)` puts a point of its top face (both from -1 to 1) on the screen.
struct Slab {
    c: Pos2,
    hw: f32,
    hh: f32,
}

impl Slab {
    fn p(&self, u: f32, v: f32) -> Pos2 {
        self.c + Vec2::new((u - v) * self.hw / 2.0, (u + v) * self.hh / 2.0)
    }
}

/// A rounded rectangle as a polygon.
fn rounded_rect(r: Rect, radius: f32) -> Vec<Pos2> {
    let radius = radius.min(r.width() / 2.0).min(r.height() / 2.0);
    if radius < 0.5 {
        return vec![r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()];
    }
    let mut v = vec![];
    for (corner, start) in [(Pos2::new(r.right() - radius, r.top() + radius), -FRAC_PI_2), (Pos2::new(r.right() - radius, r.bottom() - radius), 0.0), (Pos2::new(r.left() + radius, r.bottom() - radius), FRAC_PI_2), (Pos2::new(r.left() + radius, r.top() + radius), PI)] {
        for k in 0..=5 {
            v.push(corner + Vec2::angled(start + FRAC_PI_2 * k as f32 / 5.0) * radius);
        }
    }
    v
}

/// An icon button with a [`super::Tip`] that shows the button's own icon on its left.
pub(super) fn icon_button_tip(ui: &mut egui::Ui, icon: Icon, selected: bool, tip: super::Tip) -> Response {
    use super::WithTip;
    icon_button_bare(ui, icon, selected).tip(&tip.icon(icon))
}

fn icon_button_bare(ui: &mut egui::Ui, icon: Icon, selected: bool) -> Response {
    icon_button_sized(ui, icon, selected, BUTTON)
}

/// A plugin's icon by itself, `size` points large.
pub(super) fn plugin_icon(ui: &mut egui::Ui, icon: &[cnc_plugins::icon::Stroke], size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint_plugin_icon(ui.painter(), rect.center(), icon, size);
}

pub(super) fn paint_plugin_icon(p: &Painter, c: Pos2, icon: &[cnc_plugins::icon::Stroke], size: f32) {
    Pen { p, c, k: Colours::normal(), scale: size / BUTTON }.strokes(icon);
}

/// The button of a plugin, with the icon it draws itself.
pub(super) fn plugin_button(ui: &mut egui::Ui, icon: &[cnc_plugins::icon::Stroke], selected: bool) -> Response {
    button(ui, selected, BUTTON, |pen| pen.strokes(icon))
}

pub(super) fn icon_button_sized(ui: &mut egui::Ui, icon: Icon, selected: bool, size: f32) -> Response {
    button(ui, selected, size, |pen| pen.draw(icon))
}

fn button(ui: &mut egui::Ui, selected: bool, size: f32, draw: impl FnOnce(&Pen)) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let enabled = ui.is_enabled();
    let hovered = resp.hovered() && enabled;
    let bg = if selected {
        crate::theme::selected_fill()
    } else if hovered {
        crate::theme::hover()
    } else {
        crate::theme::panel()
    };
    if selected {
        ui.painter().rect(rect, 6.0, bg, Stroke::new(1.0_f32, ACCENT_DEEP));
    } else if hovered {
        ui.painter().rect_filled(rect, 6.0, bg);
    }
    let scale = size / BUTTON;
    draw(&Pen { p: ui.painter(), c: rect.center(), k: Colours::normal(), scale });
    resp
}

/// Draws on a 24-point grid centred on `c`.
pub(super) struct Pen<'a> {
    pub p: &'a Painter,
    pub c: Pos2,
    pub k: Colours,
    /// 1.0 on a button; smaller when the icon sits in a list row.
    pub scale: f32,
}

impl Pen<'_> {
    fn at(&self, x: f32, y: f32) -> Pos2 {
        self.c + Vec2::new(x, y) * self.scale
    }

    /// A line width that shrinks with the icon, but never below a hairline.
    fn w(&self, width: f32) -> f32 {
        width * self.scale.max(0.7)
    }

    fn stroke(&self) -> Stroke {
        Stroke::new(LINE, self.k.line)
    }

    /// What an operation starts from (the reference, the original), drawn in grey so what it
    /// makes stands out in blue.
    fn ghost(&self) -> Stroke {
        Stroke::new(LINE, GHOST)
    }

    fn ghost_line(&self, pts: &[(f32, f32)]) {
        self.p.add(Shape::line(pts.iter().map(|&(x, y)| self.at(x, y)).collect(), self.ghost()));
    }

    /// Three bars lined up against an edge (left as drawn; `turn` maps each point for the other
    /// sides): the middle one, the one that moved, blue, the others grey.
    fn aligned(&self, turn: fn(f32, f32) -> (f32, f32)) {
        let at = |x: f32, y: f32| {
            let (x, y) = turn(x, y);
            self.at(x, y)
        };
        for (i, (len, y)) in [(12.0_f32, -6.2_f32), (8.2, -0.2), (13.9, 5.8)].into_iter().enumerate() {
            let (x0, x1, h) = (-4.9, -4.9 + len, 2.05);
            let r = Rect::from_two_pos(at(x0, y - h), at(x1, y + h));
            let pts = rounded_rect(r, 0.8);
            let (fill, line) = if i == 1 { ((self.k.top, self.k.bottom), self.k.line) } else { ((GHOST_FILL, GHOST_FILL), GHOST) };
            fill_gradient(self.p, &pts, fill.0, fill.1);
            self.p.add(Shape::closed_line(pts, Stroke::new(self.w(1.2), line)));
        }
        self.p.line_segment([at(-8.7, -9.0), at(-8.7, 9.0)], self.stroke());
    }

    /// Two loose line ends (grey) and what joins them (blue): a straight line for Connect, a soft
    /// S-curve leaving and arriving along the lines for Blend; the joints are white-ringed dots.
    fn link(&self, soft: bool) {
        let (a, b) = ((-5.25_f32, 6.0_f32), (5.25_f32, -6.0_f32));
        self.ghost_line(&[(-9.75, 6.0), a]);
        self.ghost_line(&[b, (9.75, -6.0)]);
        let joint: Vec<(f32, f32)> = if soft {
            let (c1, c2) = ((1.5_f32, 6.0_f32), (-1.5_f32, -6.0_f32));
            (0..=24)
                .map(|i| {
                    let t = i as f32 / 24.0;
                    let u = 1.0 - t;
                    let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
                    (w[0] * a.0 + w[1] * c1.0 + w[2] * c2.0 + w[3] * b.0, w[0] * a.1 + w[1] * c1.1 + w[2] * c2.1 + w[3] * b.1)
                })
                .collect()
        } else {
            vec![a, b]
        };
        self.line(&joint);
        for (x, y) in [a, b] {
            self.p.add(Shape::convex_polygon(self.disc(x, y, 2.2), self.k.back, Stroke::NONE));
            self.p.add(Shape::convex_polygon(self.disc(x, y, 1.3), self.k.line, Stroke::NONE));
        }
    }

    /// A quarter arc about (`cx`, `cy`) from angle `a0` (radians, y down) a quarter turn on.
    fn quarter(&self, cx: f32, cy: f32, r: f32, a0: f32) -> Vec<(f32, f32)> {
        (0..=10).map(|i| a0 + i as f32 / 10.0 * FRAC_PI_2).map(|a| (cx + a.cos() * r, cy + a.sin() * r)).collect()
    }

    fn line(&self, pts: &[(f32, f32)]) {
        self.p.add(Shape::line(pts.iter().map(|&(x, y)| self.at(x, y)).collect(), self.stroke()));
    }

    /// A filled, outlined area: the gradient inside, the blue line round it.
    fn solid(&self, pts: Vec<Pos2>) {
        fill_gradient(self.p, &pts, self.k.top, self.k.bottom);
        self.p.add(Shape::closed_line(pts, self.stroke()));
    }

    /// A plain white area with an outline (a part in front, or a hollow one).
    fn hollow(&self, pts: Vec<Pos2>) {
        fill_gradient(self.p, &pts, self.k.back, self.k.back);
        self.p.add(Shape::closed_line(pts, self.stroke()));
    }

    fn outline(&self, pts: Vec<Pos2>) {
        self.p.add(Shape::closed_line(pts, self.stroke()));
    }

    fn dashed(&self, pts: &[Pos2]) {
        self.p.extend(Shape::dashed_line(pts, self.stroke(), 3.0, 2.4));
    }

    fn dashed_rect(&self, r: Rect) {
        self.dashed(&[r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()]);
    }

    fn rrect(&self, x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<Pos2> {
        rounded_rect(Rect::from_center_size(self.at(x, y), Vec2::new(w, h)), r)
    }

    fn node(&self, x: f32, y: f32) {
        let pts = rounded_rect(Rect::from_center_size(self.at(x, y), Vec2::splat(5.0)), 1.0);
        fill_gradient(self.p, &pts, self.k.back, self.k.back);
        self.p.add(Shape::closed_line(pts, Stroke::new(1.4_f32, self.k.line)));
    }

    /// A small filled disc.
    fn dot(&self, x: f32, y: f32) {
        let pts = self.disc(x, y, 2.3);
        self.solid(pts);
    }

    fn disc(&self, x: f32, y: f32, r: f32) -> Vec<Pos2> {
        (0..32).map(|i| self.at(x, y) + Vec2::angled(i as f32 / 32.0 * TAU) * r).collect()
    }

    fn polygon(&self, n: usize, r_out: f32, r_in: Option<f32>, cx: f32, cy: f32) -> Vec<Pos2> {
        let k = if r_in.is_some() { n * 2 } else { n };
        (0..k)
            .map(|i| {
                let a = -FRAC_PI_2 + i as f32 / k as f32 * TAU;
                let r = if i % 2 == 1 { r_in.unwrap_or(r_out) } else { r_out };
                self.at(cx + a.cos() * r, cy + a.sin() * r)
            })
            .collect()
    }

    fn ellipse(&self, cx: f32, cy: f32, rx: f32, ry: f32) -> Vec<Pos2> {
        (0..40).map(|i| i as f32 / 40.0 * TAU).map(|a| self.at(cx + a.cos() * rx, cy + a.sin() * ry)).collect()
    }

    fn arrow_head(&self, tip: Pos2, dir: Vec2) {
        let side = Vec2::new(-dir.y, dir.x) * 3.2;
        self.p.add(Shape::convex_polygon(vec![tip, tip - dir * 4.5 + side, tip - dir * 4.5 - side], self.k.line, Stroke::NONE));
    }

    /// An open, thin arrow head (two short strokes) — elegant rather than a filled wedge.
    fn thin_arrow(&self, tip: Pos2, dir: Vec2) {
        let n = Vec2::new(-dir.y, dir.x);
        let thin = Stroke::new(1.3_f32, self.k.line);
        self.p.line_segment([tip, tip - dir * 3.6 + n * 2.6], thin);
        self.p.line_segment([tip, tip - dir * 3.6 - n * 2.6], thin);
    }

    /// Draw the slab (top, left and right side) and return it, to draw the work on its top.
    fn slab(&self) -> Slab {
        let w = self.wood();
        let (hw, hh, t) = (15.0 * self.scale, 7.5 * self.scale, 4.5 * self.scale);
        let c = self.at(0.0, -2.5);
        let left = vec![c + Vec2::new(-hw, 0.0), c + Vec2::new(0.0, hh), c + Vec2::new(0.0, hh + t), c + Vec2::new(-hw, t)];
        let right = vec![c + Vec2::new(0.0, hh), c + Vec2::new(hw, 0.0), c + Vec2::new(hw, t), c + Vec2::new(0.0, hh + t)];
        let top = vec![c + Vec2::new(-hw, 0.0), c + Vec2::new(0.0, -hh), c + Vec2::new(hw, 0.0), c + Vec2::new(0.0, hh)];
        fill_gradient(self.p, &left, w.left.0, w.left.1);
        fill_gradient(self.p, &right, w.right.0, w.right.1);
        fill_gradient(self.p, &top, w.top.0, w.top.1);
        for face in [left, right, top] {
            self.p.add(Shape::closed_line(face, Stroke::new(self.w(1.0), w.edge)));
        }
        Slab { c, hw, hh }
    }

    fn wood(&self) -> Wood {
        let k = self.k;
        Wood {
            top: (k.top, k.bottom),
            pit: (shade(k.bottom, 0.78), shade(k.top, 0.92)),
            left: (shade(k.bottom, 1.0), shade(k.bottom, 0.8)),
            right: (shade(k.bottom, 0.76), shade(k.bottom, 0.58)),
            edge: shade(k.line, 0.85),
            groove: shade(k.line, 0.55),
            through: shade(k.line, 0.28),
            lip: Color32::from_rgb(0xea, 0xfa, 0xff),
        }
    }

    /// A corner of two edges with its arc: the edges end where the arc starts, the corner they
    /// left behind shows faintly, the arc stands out in red. Rounded off (the arc cuts the corner)
    /// or an ear (a circle round the corner point, open towards the edges).
    fn corner_icon(&self, kind: shape_edit::CornerKind) {
        let v = (-9.0_f32, 0.0_f32);
        let (u1, u2) = ((0.9138_f32, -0.4061_f32), (0.9138_f32, 0.4061_f32));
        let along = |u: (f32, f32), t: f32| (v.0 + u.0 * t, v.1 + u.1 * t);
        let (reach, arc): (f32, Vec<(f32, f32)>) = if kind == shape_edit::CornerKind::Chamfer {
            // one straight cut across the corner
            let t = 8.0;
            (t, vec![along(u2, t), along(u1, t)])
        } else if kind == shape_edit::CornerKind::Ear {
            // a circle about the corner: from one edge round the outside to the other
            let r = 6.0;
            let a0 = u2.1.atan2(u2.0);
            let pts = (0..=20).map(|i| a0 + i as f32 / 20.0 * (std::f32::consts::TAU - 2.0 * a0)).map(|a| (v.0 + r * a.cos(), v.1 + r * a.sin())).collect();
            (r, pts)
        } else {
            // a quarter-ish arc touching both edges, its centre inside the corner
            let (r, t) = (4.0, 9.0);
            let c = (v.0 + r / 0.4061, v.1);
            let start = along(u2, t);
            let a0 = (start.1 - c.1).atan2(start.0 - c.0);
            let sweep = std::f32::consts::TAU - 2.0 * a0;
            let pts = (0..=16).map(|i| a0 + i as f32 / 16.0 * sweep).map(|a| (c.0 + r * a.cos(), c.1 + r * a.sin())).collect();
            (t, pts)
        };
        let faint = Stroke::new(1.2_f32, self.k.line.gamma_multiply(0.35));
        let edge = Stroke::new(2.6_f32, self.k.line);
        let red = Stroke::new(2.6_f32, Color32::from_rgb(0xe0, 0x4b, 0x3a));
        for u in [u1, u2] {
            let (a, b, end) = (along(u, 0.0), along(u, reach), along(u, 20.0));
            self.p.line_segment([self.at(a.0, a.1), self.at(b.0, b.1)], faint);
            self.p.line_segment([self.at(b.0, b.1), self.at(end.0, end.1)], edge);
        }
        self.p.add(Shape::line(arc.iter().map(|(x, y)| self.at(*x, *y)).collect(), red));
    }

    /// What a plugin drew as its icon.
    pub(super) fn strokes(&self, icon: &[cnc_plugins::icon::Stroke]) {
        use cnc_plugins::icon::Kind;
        for s in icon {
            let pts: Vec<Pos2> = s.points.iter().map(|p| self.at(p[0], p[1])).collect();
            match s.kind {
                Kind::Solid => self.solid(pts),
                Kind::Hollow => self.hollow(pts),
                Kind::Outline => self.outline(pts),
                Kind::Line => drop(self.p.add(Shape::line(pts, self.stroke()))),
                Kind::Dashed => self.dashed(&pts),
                Kind::Node => s.points.iter().for_each(|p| self.node(p[0], p[1])),
            }
        }
    }

    pub(super) fn draw(&self, icon: Icon) {
        if let Some((_, draw)) = ICONS.iter().find(|(i, _)| *i == icon) {
            draw(self);
        }
    }

    /// An upright shape and an arrow turning round it, anticlockwise (`side` 1) or clockwise (-1).
    fn turned(&self, side: f32) {
        self.solid(self.rrect(0.0, 2.0, 8.0, 11.0, 1.5));
        let r = 9.5;
        // screen angles run clockwise (y points down): anticlockwise is falling angles
        let at = |deg: f32| {
            let a = deg.to_radians();
            self.at(side * r * a.cos(), 1.0 + r * a.sin())
        };
        let (from, to) = (25.0_f32, -200.0_f32);
        let pts: Vec<Pos2> = (0..=28).map(|i| at(from + (to - from) * i as f32 / 28.0)).collect();
        self.p.add(Shape::line(pts, self.stroke()));
        let a = to.to_radians();
        self.thin_arrow(at(to), Vec2::new(side * a.sin(), -a.cos()).normalized());
    }

    /// A shape, the mirror line, and its reflection; `flip` turns the picture the way it mirrors.
    fn mirrored(&self, flip: fn(f32, f32) -> (f32, f32)) {
        let (a, b) = (flip(0.0, -11.0), flip(0.0, 11.0));
        self.dashed(&[self.at(a.0, a.1), self.at(b.0, b.1)]);
        let left = [flip(-3.0, -7.0), flip(-3.0, 7.0), flip(-11.0, 7.0)].map(|(x, y)| self.at(x, y));
        let right = [flip(3.0, -7.0), flip(3.0, 7.0), flip(11.0, 7.0)].map(|(x, y)| self.at(x, y));
        self.solid(left.to_vec());
        self.hollow(right.to_vec());
    }

    /// A cut round the slab's top, `reach` out from its middle.
    fn cut_round(&self, slab: &Slab, reach: f32, colour: Color32, width: f32) {
        let mut pts: Vec<Pos2> = [(-reach, -reach), (reach, -reach), (reach, reach), (-reach, reach)].iter().map(|&(u, v)| slab.p(u, v)).collect();
        pts.push(pts[0]);
        self.p.add(Shape::line(pts, Stroke::new(self.w(width), colour)));
    }

    /// The part that stays in the middle of the slab, lifted a little with a light edge.
    fn part_left(&self, slab: &Slab) {
        let w = self.wood();
        let part: Vec<Pos2> = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].iter().map(|&(u, v)| slab.p(u, v)).collect();
        fill_gradient(self.p, &part, w.top.0, w.top.1);
        self.p.add(Shape::closed_line(part, Stroke::new(self.w(1.0), w.edge)));
    }

    /// The frame of what a zoom icon looks at.
    fn zoomed(&self) -> Rect {
        Rect::from_center_size(self.at(-3.0, -3.0), Vec2::new(16.0, 14.0))
    }

    /// The magnifying glass of a zoom icon.
    fn lens(&self) {
        let lens = self.at(5.0, 5.0);
        self.p.line_segment([lens + Vec2::splat(3.4), lens + Vec2::splat(7.0)], Stroke::new(LINE + 0.8, self.k.line));
        let ring: Vec<Pos2> = (0..32).map(|i| lens + Vec2::angled(i as f32 / 32.0 * TAU) * 4.8).collect();
        self.hollow(ring);
    }

    /// The two overlapping squares of a boolean operation; the gradient area is what it keeps.
    fn two_squares(&self) -> [Rect; 2] {
        [Rect::from_center_size(self.at(-3.0, -3.0), Vec2::splat(14.0)), Rect::from_center_size(self.at(3.0, 3.0), Vec2::splat(14.0))]
    }
}

/// The small picture of what a toolpath does, for a row of the toolpath list: the same slab as the
/// operation buttons, smaller (`size` is its width in points).
pub(in crate::app) fn operation_icon(p: &Painter, c: Pos2, strategy: &crate::toolpath::Strategy, size: f32) {
    use crate::toolpath::Strategy;
    let icon = match strategy {
        Strategy::Profile { tabs: true, .. } => Icon::Cutout,
        Strategy::Profile { .. } => Icon::Profile,
        Strategy::Pocket { .. } => Icon::Pocket,
        Strategy::Drill => Icon::Drill,
        Strategy::VCarve { .. } => Icon::VCarve,
        Strategy::Slot { .. } => Icon::Slot,
    };
    Pen { p, c, k: Colours::normal(), scale: size / 30.0 }.draw(icon);
}
