//! [`Item`]: a shape with an id, ready for the [`crate::Editor`].

use crate::Guid;
use crate::forms::{Compound, Dim, Flip, Grip, GripKind, Path, Shape, Spline, SplineNode};
use crate::snap::SnapKind;
use crate::geometry::{dist_to_segment, point_in_ring, Contour};
use crate::{Editable, Pt};
use serde::{Deserialize, Serialize};

/// Where a shape was imported from, so it can be read from disk again.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Source {
    /// The file's path as it was when the shape came in.
    pub file: String,
    /// The format's short name ("DXF").
    pub format: String,
    /// Which of the file's shapes this is (in the order the importer made them), so a reload
    /// knows what to read back into it. A copy keeps the number of its original.
    pub index: usize,
    /// How far the import moved the drawing (mm). Only for files saved before `was`.
    pub offset: Pt,
    /// The shape's bounds as it is in the file (lower left, upper right): with its bounds in the
    /// drawing they say how it was moved and scaled since, and a reload does the same to what the
    /// file has now. Older project files have none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub was: Option<[Pt; 2]>,
    /// How far (degrees, anticlockwise) the shape was turned since it came from the file, after
    /// `flip`. Bounds can't tell a turn, so a reload turns what the file has now the same way.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub turn: f64,
    /// The shape was mirrored left ↔ right since (before `turn`; a top ↔ bottom mirror is one
    /// left ↔ right plus a half turn).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub flip: bool,
    /// Millimetres per drawing unit chosen at the import, for a file that names no unit (#66): a
    /// reload reads it the same way.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit_mm: Option<f64>,
    /// The file's layers left out at the import (#68): a reload leaves them out too, so the shapes
    /// keep their numbers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skip_layers: Vec<String>,
}

fn is_zero(v: &f64) -> bool {
    *v == 0.0
}

impl Source {
    /// A source for shape `index` of `file`, as it lies in the file (bounds `was`).
    pub fn new(file: impl Into<String>, format: impl Into<String>, index: usize, was: Option<[Pt; 2]>) -> Self {
        Source { file: file.into(), format: format.into(), index, offset: [0.0, 0.0], was, turn: 0.0, flip: false, unit_mm: None, skip_layers: Vec::new() }
    }

    /// The shape was turned by `deg` (anticlockwise).
    pub fn turned(&mut self, deg: f64) {
        self.turn = (self.turn + deg).rem_euclid(360.0);
    }

    /// The shape was mirrored. With the turn kept as "mirror left ↔ right, then turn", a left ↔
    /// right mirror on top negates the turn and a top ↔ bottom one makes it 180° − turn.
    pub fn flipped(&mut self, flip: Flip) {
        let turn = match flip {
            Flip::Horizontal => -self.turn,
            Flip::Vertical => 180.0 - self.turn,
        };
        self.turn = turn.rem_euclid(360.0);
        self.flip = !self.flip;
    }

    /// `shape` from the file turned (and mirrored) the way this shape was since, about the origin.
    pub fn orient(&self, shape: &Shape) -> Shape {
        let s = if self.flip { shape.mirrored([0.0, 0.0], Flip::Horizontal) } else { shape.clone() };
        if self.turn == 0.0 { s } else { s.rotated([0.0, 0.0], self.turn) }
    }

    /// The other way: `shape` from the drawing turned back as it lies in the file.
    pub fn unorient(&self, shape: &Shape) -> Shape {
        let s = if self.turn == 0.0 { shape.clone() } else { shape.rotated([0.0, 0.0], -self.turn) };
        if self.flip { s.mirrored([0.0, 0.0], Flip::Horizontal) } else { s }
    }
}

/// A shape in a drawing, with the id the selection refers to.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub id: Guid,
    pub shape: Shape,
    /// The file the shape was imported from, if it was. Any shape can have one. Old project files
    /// have none.
    #[serde(default)]
    pub source: Option<Source>,
    /// The groups the shape is in, innermost first: a group inside a group lists both. Picking any
    /// member picks the whole outermost group; ungrouping takes the shape out of its outermost
    /// group only. Old project files have none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<Guid>,
    /// Sizes typed as a formula or variable (e.g. `Höhe = "hoehe"`): the expression is the source
    /// of truth and the shape's number is derived from it whenever the variables change. Old
    /// project files have none.
    #[serde(default)]
    pub bound: Vec<(Dim, String)>,
    /// How far (mm) a size's dimension line was pulled out from where it starts, or pushed in
    /// (negative), by dragging it. Old project files have none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dim_offsets: Vec<(Dim, f64)>,
    /// Sides (across x, across y) whose size a distance constraint on the shape holds: set by the
    /// app before the editor looks at the shape, never saved. Their handles do nothing.
    #[serde(skip)]
    pub locked: (bool, bool),
    /// The layer the shape is on (ids start at 1). Old project files have all shapes on layer 1.
    #[serde(default = "first_layer")]
    pub layer: u32,
    /// The shape's layer is switched off: set by the app before the editor looks at the shape,
    /// never saved. A hidden shape can't be picked, snapped to or selected.
    #[serde(skip)]
    pub hidden: bool,
    /// The shape's layer is locked: it stays visible but nothing can be done with it (no picking,
    /// selecting, snapping). Set by the app like `hidden`, never saved.
    #[serde(skip)]
    pub frozen: bool,
    /// The outlines the shape shows and is milled along while a relation bends it — a text poured
    /// into a closed outline ([`crate::vector::envelope`]): set by the app every frame from the
    /// relation, never saved. The shape itself stays as it is, so removing the relation brings it
    /// back unchanged. `None`: the shape's own outlines.
    #[serde(skip)]
    pub fitted: Option<Vec<Contour>>,
    /// Whether the shape may be resized or node-edited on its own. `true` for an ordinary shape;
    /// `false` for one whose outline is produced by a relation to another shape (a text poured into
    /// an outline, an offset ghost): it can still be selected and moved, but not reshaped — that
    /// would fight what drives it. One homogeneous capability the selection box and the resize
    /// handles follow (no per-feature flags). Set by the app every frame, never saved.
    #[serde(skip, default = "yes")]
    pub resizable: bool,
    /// A reference that never moves: the material plate or a construction line, added for a
    /// moment while constraints are picked, measured and solved. A constraint measures from it; the
    /// other end always gives way. Never saved.
    #[serde(skip)]
    pub fixed: bool,
    /// The item stands for a construction line (see `constraints::guide_item`): a line only, with
    /// no points of its own to pick. Never saved.
    #[serde(skip)]
    pub guide: bool,
}

/// The default for [`Item::resizable`]: an ordinary shape is resizable.
fn yes() -> bool {
    true
}

fn first_layer() -> u32 {
    1
}

/// Whether the items with these ids can be grouped: they are at least two things, where a whole
/// group counts as one thing (a single group, however many shapes it holds, is nothing to group).
pub fn can_group(items: &[Item], ids: &[Guid]) -> bool {
    let mut units: Vec<(bool, Guid)> = Vec::new();
    for item in items.iter().filter(|i| ids.contains(&i.id)) {
        let unit = match item.groups.last() {
            Some(group) => (true, *group),
            None => (false, item.id),
        };
        if !units.contains(&unit) {
            units.push(unit);
        }
    }
    units.len() >= 2
}

/// Put the items with these ids (and the rest of their outermost groups) into a new group
/// `group_id`. Groups inside groups work: a group that is grouped becomes part of the new one.
/// Returns whether anything was grouped (see [`can_group`]).
pub fn group_items(items: &mut [Item], ids: &[Guid], group_id: Guid) -> bool {
    if !can_group(items, ids) {
        return false;
    }
    let tops: Vec<Guid> = items.iter().filter(|i| ids.contains(&i.id)).filter_map(|i| i.groups.last().copied()).collect();
    let members: Vec<usize> = (0..items.len()).filter(|&k| ids.contains(&items[k].id) || items[k].groups.last().is_some_and(|g| tops.contains(g))).collect();
    for k in members {
        items[k].groups.push(group_id);
    }
    true
}

/// Take the items with these ids (and the rest of their outermost groups) out of their outermost
/// group: the group is dissolved, a group inside it stays. Returns whether there was a group.
pub fn ungroup_items(items: &mut [Item], ids: &[Guid]) -> bool {
    let tops: Vec<Guid> = items.iter().filter(|i| ids.contains(&i.id)).filter_map(|i| i.groups.last().copied()).collect();
    for item in items.iter_mut() {
        if item.groups.last().is_some_and(|g| tops.contains(g)) {
            item.groups.pop();
        }
    }
    !tops.is_empty()
}

impl Item {
    /// Whether one of this shape's bound sizes uses the variable.
    pub fn uses_variable(&self, name: &str) -> bool {
        let uses = |e: &str| crate::calc::names_in(e).iter().any(|n| n == name);
        self.bound.iter().any(|(_, e)| uses(e)) || self.corner_exprs().any(uses) || matches!(&self.shape, Shape::Generated(g) if g.uses_variable(name))
    }

    /// The formulas of the corner radii (rounded corners and ears).
    fn corner_exprs(&self) -> impl Iterator<Item = &str> {
        let paths: Vec<&Path> = paths(&self.shape).unwrap_or_default();
        paths.into_iter().flat_map(|p| p.corners.iter().filter_map(|c| c.expr.as_deref()))
    }

    /// Change every corner of the shape's paths by `f`; returns whether one changed.
    /// The corner radii typed as formulas.
    pub fn corner_formulas(&self) -> Vec<&str> {
        let paths: Vec<&crate::Path> = match &self.shape {
            Shape::Path(p) => vec![p],
            Shape::Compound(c) => c.paths.iter().collect(),
            _ => vec![],
        };
        paths.into_iter().flat_map(|p| p.corners.iter()).filter_map(|c| c.expr.as_deref()).collect()
    }

    fn map_corners(&mut self, mut f: impl FnMut(&mut crate::vector::Corner) -> bool) -> bool {
        let mut changed = false;
        match &mut self.shape {
            Shape::Path(p) => p.corners.iter_mut().for_each(|c| changed |= f(c)),
            Shape::Compound(c) => c.paths.iter_mut().flat_map(|p| p.corners.iter_mut()).for_each(|c| changed |= f(c)),
            _ => {}
        }
        changed
    }

    /// Work the corner radii out again from their formulas (one that can't be worked out keeps
    /// its radius). Returns whether a radius changed.
    pub fn resolve_corners(&mut self, lookup: &dyn crate::calc::Lookup) -> bool {
        self.map_corners(|c| {
            let Some(v) = c.expr.as_deref().and_then(|e| crate::calc::eval_len(e, lookup).ok()) else { return false };
            let v = v.max(0.0);
            let changed = (v - c.radius).abs() > 1e-9;
            c.radius = v;
            changed
        })
    }

    /// A variable was renamed: bound sizes use the new name. Returns whether anything changed.
    pub fn rename_variable(&mut self, from: &str, to: &str) -> bool {
        let used = self.uses_variable(from);
        if used {
            if let Shape::Generated(g) = &mut self.shape {
                g.rename_variable(from, to);
            }
            for (_, e) in &mut self.bound {
                *e = crate::calc::rename_in(e, from, to);
            }
            self.map_corners(|c| {
                if let Some(e) = &mut c.expr {
                    *e = crate::calc::rename_in(e, from, to);
                }
                true
            });
        }
        used
    }

    /// A variable was deleted: sizes bound to it become plain numbers (they keep their value).
    /// Returns whether anything changed.
    pub fn release_variable(&mut self, name: &str) -> bool {
        let before = self.bound.len();
        self.bound.retain(|(_, e)| !crate::calc::names_in(e).iter().any(|n| n == name));
        // a corner keeps its radius, the formula goes
        let corners = self.map_corners(|c| {
            let uses = c.expr.as_deref().is_some_and(|e| crate::calc::names_in(e).iter().any(|n| n == name));
            if uses {
                c.expr = None;
            }
            uses
        });
        let generated = match &mut self.shape {
            Shape::Generated(g) => g.release_variable(name),
            _ => false,
        };
        self.bound.len() != before || corners || generated
    }

    pub fn new(id: Guid, shape: impl Into<Shape>) -> Self {
        Item { id, shape: shape.into(), source: None, groups: vec![], bound: vec![], dim_offsets: vec![], locked: (false, false), layer: 1, hidden: false, frozen: false, fitted: None, resizable: true, fixed: false, guide: false }
    }

    /// The outlines the shape shows and is milled along: bent ones while a relation bends it (see
    /// [`Item::fitted`]), else its own. Everything that draws, picks or mills a shape reads these.
    /// The bent outlines a relation gave it become the shape itself, as curves: what it shows is
    /// then what it is (a poured text turned into curves keeps its bent letters). Returns whether
    /// it had any.
    pub fn bake_fitted(&mut self) -> bool {
        let Some(bent) = self.fitted.take() else { return false };
        self.shape = crate::forms::curves_from(bent);
        self.resizable = true;
        true
    }

    pub fn outlines(&self) -> Vec<Contour> {
        self.fitted.clone().unwrap_or_else(|| self.shape.contours())
    }

    /// Toggle a spline node between smooth and corner. `index` is the editor node index
    /// (triple-encoded: 3*i+1 is a pos node). Returns the new item or `None` if the shape is
    /// not a spline, the index is not a pos node, or it is out of range.
    pub fn toggle_spline_node(&self, index: usize) -> Option<Self> {
        let Shape::Spline(s) = &self.shape else { return None };
        if index % 3 != 1 {
            return None;
        }
        let si = index / 3;
        if si >= s.nodes.len() {
            return None;
        }
        let mut nodes = s.nodes.clone();
        if nodes[si].smooth {
            nodes[si].smooth = false;
            nodes[si].cp_in = nodes[si].pos;
            nodes[si].cp_out = nodes[si].pos;
        } else {
            nodes[si].smooth = true;
        }
        let mut sp = Spline::new(nodes, s.closed);
        if sp.nodes[si].smooth {
            recompute_smooth_handles(&mut sp, si);
        }
        Some(Item { shape: sp.into(), ..self.clone() })
    }
}

/// How far the shape is turned (degrees), for the classes that can be.
fn rotation_of(shape: &Shape) -> f64 {
    match shape {
        Shape::Rect(s) => s.rotation,
        Shape::Ellipse(s) => s.rotation,
        Shape::Polygon(s) => s.rotation,
        Shape::Text(s) => s.rotation,
        Shape::Generated(s) => s.rotation,
        Shape::Circle(_) | Shape::Arc(_) | Shape::Path(_) | Shape::Compound(_) | Shape::Spline(_) | Shape::Slot(_) | Shape::RefImage(_) => 0.0,
    }
}

/// The paths whose nodes can be edited, if the shape has any. A slot offers its centre-line, so it
/// is edited exactly like an open polyline.
fn paths(shape: &Shape) -> Option<Vec<&Path>> {
    match shape {
        Shape::Path(p) => Some(vec![p]),
        Shape::Compound(c) => Some(c.paths.iter().collect()),
        Shape::Slot(s) => Some(vec![&s.line]),
        _ => None,
    }
}

/// Rebuild the shape after changing its paths.
fn with_paths(shape: &Shape, f: impl FnOnce(&mut Vec<Path>) -> bool) -> Option<Shape> {
    let mut list: Vec<Path> = paths(shape)?.into_iter().cloned().collect();
    if !f(&mut list) {
        return None;
    }
    Some(match shape {
        Shape::Path(_) => Shape::Path(list.remove(0)),
        Shape::Slot(s) => Shape::Slot(s.with_line(list.remove(0))),
        _ => Shape::Compound(Compound::new(list)),
    })
}

/// Recompute the control handles of a smooth node based on its neighbours.
fn recompute_smooth_handles(spline: &mut Spline, i: usize) {
    let n = spline.nodes.len();
    if n < 2 || !spline.nodes[i].smooth {
        return;
    }
    let prev_pos = if i == 0 {
        if spline.closed { spline.nodes[n - 1].pos } else { spline.nodes[0].pos }
    } else {
        spline.nodes[i - 1].pos
    };
    let next_pos = if i == n - 1 {
        if spline.closed { spline.nodes[0].pos } else { spline.nodes[n - 1].pos }
    } else {
        spline.nodes[i + 1].pos
    };
    let p = spline.nodes[i].pos;
    let dx = next_pos[0] - prev_pos[0];
    let dy = next_pos[1] - prev_pos[1];
    let len = (dx * dx + dy * dy).sqrt().max(1e-12);
    let ux = dx / len;
    let uy = dy / len;
    let d_in = crate::geometry::dist(prev_pos, p);
    let d_out = crate::geometry::dist(p, next_pos);
    let arm_in = d_in * 0.3;
    let arm_out = d_out * 0.3;
    spline.nodes[i].cp_in = [p[0] - ux * arm_in, p[1] - uy * arm_in];
    spline.nodes[i].cp_out = [p[0] + ux * arm_out, p[1] + uy * arm_out];
}

impl Editable for Item {
    fn id(&self) -> Guid {
        self.id
    }

    fn bounds(&self) -> Option<(Pt, Pt)> {
        match &self.fitted {
            Some(fitted) => crate::geometry::bounds_of(fitted),
            None => self.shape.bounds(),
        }
    }

    fn rotation(&self) -> Option<f64> {
        self.shape.own_rotation()
    }

    fn centre_point(&self) -> Option<Pt> {
        // an arc's centre is the circle's centre, which can sit outside its bounding box
        if let Shape::Arc(a) = &self.shape {
            return Some(a.center);
        }
        self.bounds().map(|(lo, hi)| [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0])
    }

    fn hidden(&self) -> bool {
        self.hidden
    }

    fn group(&self) -> Option<Guid> {
        self.groups.last().copied()
    }

    fn frozen(&self) -> bool {
        self.frozen
    }

    fn layer(&self) -> u32 {
        self.layer
    }

    fn hit(&self, p: Pt, tol: f64) -> bool {
        if self.hidden || self.frozen {
            return false;
        }
        let contours = self.outlines();
        if contours.iter().any(|c| c.segments().any(|(a, b)| dist_to_segment(p, a, b) <= tol)) {
            return true;
        }
        // the centre mark of a rectangle, circle, ellipse or polygon picks it too (and moves it)
        let centre = match &self.shape {
            Shape::Rect(r) => Some(r.center),
            Shape::Circle(c) => Some(c.center),
            Shape::Ellipse(e) => Some(e.center),
            Shape::Polygon(g) => Some(g.center),
            _ => None,
        };
        if centre.is_some_and(|c| crate::geometry::dist(c, p) <= tol) {
            return true;
        }
        // a vector is picked on its line, so a selection box can start
        // inside a big outline; only text is picked anywhere in its box (letters are thin).
        // A poured text (fitted set) is the exception: it is picked on its letters only, so the
        // envelope outline it fills stays clickable underneath — its box would swallow every click.
        self.fitted.is_none() && matches!(self.shape, Shape::Text(_) | Shape::RefImage(_)) && self.bounds().is_some_and(|(lo, hi)| p[0] >= lo[0] && p[0] <= hi[0] && p[1] >= lo[1] && p[1] <= hi[1])
    }

    /// Whether `p` lies inside the shape's filled area (even-odd), e.g. for "click inside" tools.
    fn contains(&self, p: Pt) -> bool {
        self.outlines().iter().filter(|c| c.closed).filter(|c| point_in_ring(p, &c.pts)).count() % 2 == 1
    }

    fn translated(&self, dx: f64, dy: f64) -> Self {
        Item { shape: self.shape.translated(dx, dy), ..self.clone() }
    }

    fn scaled(&self, anchor: Pt, sx: f64, sy: f64) -> Self {
        Item { shape: self.shape.scaled(anchor, sx, sy), ..self.clone() }
    }

    fn rotated(&self, about: Pt, deg: f64) -> Self {
        let mut item = Item { shape: self.shape.rotated(about, deg), ..self.clone() };
        if let Some(source) = &mut item.source {
            source.turned(deg);
        }
        item
    }

    /// Handles can't change a size that is tied to a formula. The sizes are the shape's own
    /// width and height, so a shape turned a quarter swaps the two; one turned any other way can't
    /// say which box side is which, so every side counts as locked.
    fn locked_axes(&self) -> (bool, bool) {
        if self.bound.is_empty() {
            return self.locked;
        }
        let (mut width, mut height) = (false, false);
        for (dim, _) in &self.bound {
            match dim {
                Dim::Width => width = true,
                Dim::Height => height = true,
                // one number sizes the whole shape
                Dim::Diameter | Dim::Radius | Dim::TextHeight => (width, height) = (true, true),
            }
        }
        let turn = rotation_of(&self.shape).rem_euclid(180.0);
        let (x, y) = if turn < 1e-6 || 180.0 - turn < 1e-6 {
            (width, height)
        } else if (turn - 90.0).abs() < 1e-6 {
            (height, width)
        } else {
            (width || height, width || height)
        };
        (x || self.locked.0, y || self.locked.1)
    }

    fn grips(&self) -> Vec<Grip> {
        self.shape.grips()
    }

    fn with_grip(&self, kind: GripKind, p: Pt) -> Self {
        Item { shape: self.shape.with_grip(kind, p), ..self.clone() }
    }

    fn snap_points(&self) -> Vec<(Pt, SnapKind)> {
        let mut out = vec![];
        if self.hidden || self.frozen {
            return out;
        }
        let centre = match &self.shape {
            Shape::Rect(r) => Some(r.center),
            Shape::Circle(c) => Some(c.center),
            Shape::Arc(a) => Some(a.center),
            Shape::Ellipse(e) => Some(e.center),
            Shape::Polygon(p) => Some(p.center),
            Shape::Text(t) => Some(t.center),
            Shape::RefImage(r) => Some(r.center),
            Shape::Generated(g) => Some(g.origin),
            Shape::Path(_) | Shape::Compound(_) | Shape::Spline(_) | Shape::Slot(_) => None,
        };
        out.extend(centre.map(|c| (c, SnapKind::Centre)));
        // corners and edge middles of shapes made of straight segments
        let straight = match &self.shape {
            Shape::Rect(r) => r.corner_radius <= 0.0,
            Shape::Polygon(_) | Shape::Path(_) | Shape::Compound(_) => true,
            Shape::Spline(_) => false,
            _ => false,
        };
        if straight {
            for c in self.shape.contours() {
                out.extend(c.pts.iter().map(|p| (*p, SnapKind::Node)));
                out.extend(c.segments().map(|(a, b)| ([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0], SnapKind::MidPoint)));
            }
        }
        // a plugin's shape offers the corners of its outlines, as the lines and splines they are
        if let Shape::Generated(g) = &self.shape {
            for shape in g.shapes() {
                out.extend(Item::new(self.id, shape).snap_points());
            }
        }
        if let Shape::Spline(s) = &self.shape {
            out.extend(s.nodes.iter().map(|n| (n.pos, SnapKind::Node)));
        }
        // an arc, like a line, offers its two end points for measuring and snapping
        if let Shape::Arc(a) = &self.shape {
            let end = |angle: f64| [a.center[0] + a.radius * angle.cos(), a.center[1] + a.radius * angle.sin()];
            out.push((end(a.start), SnapKind::Node));
            out.push((end(a.end), SnapKind::Node));
        }
        out
    }

    fn is_point_node(&self, index: usize) -> bool {
        // a spline's nodes come as (handle in, point, handle out)
        !matches!(self.shape, Shape::Spline(_)) || index % 3 == 1
    }

    fn nodes(&self) -> Option<Vec<Pt>> {
        if let Shape::Spline(s) = &self.shape {
            let mut pts = Vec::with_capacity(s.nodes.len() * 3);
            for n in &s.nodes {
                pts.push(n.cp_in);
                pts.push(n.pos);
                pts.push(n.cp_out);
            }
            return Some(pts);
        }
        Some(paths(&self.shape)?.into_iter().flat_map(|p| p.points.iter().copied()).collect())
    }

    fn keeps_proportions(&self) -> bool {
        // an arc is a piece of a circle: a handle may only grow it evenly (changing the radius), it
        // must never be stretched into an ellipse. Circles and reference images keep proportions too.
        matches!(self.shape, Shape::Circle(_) | Shape::Arc(_) | Shape::RefImage(_))
    }

    /// A circle and an ellipse show a ring with side handles, an open vector (a line or a polyline)
    /// shows its nodes and segments to edit one by one; everything else the box.
    fn selection_style(&self) -> crate::SelectionStyle {
        // a shape that may not be resized (a poured text, an offset ghost) shows driven: a dashed
        // box, no handles — selectable and movable, not reshaped
        if !self.resizable || !self.shape.resizable() {
            return crate::SelectionStyle::Driven;
        }
        match &self.shape {
            Shape::Circle(_) | Shape::Ellipse(_) => crate::SelectionStyle::Ring,
            Shape::Path(p) if !p.closed && p.points.len() >= 2 => crate::SelectionStyle::Polyline,
            // a slot is edited by its centre-line, exactly like an open polyline
            Shape::Slot(_) => crate::SelectionStyle::Polyline,
            // an open spline too: its points drag (their curve handles go along), its curves
            // move across themselves
            Shape::Spline(s) if !s.closed && s.nodes.len() >= 2 => crate::SelectionStyle::Polyline,
            // a text keeps its proportions: it is pulled at its corners only
            Shape::Text(_) => crate::SelectionStyle::Corners,
            _ => crate::SelectionStyle::Box,
        }
    }

    fn segments(&self) -> Vec<(usize, usize)> {
        if let Shape::Spline(s) = &self.shape {
            let n = s.nodes.len();
            let m = if s.closed { n } else { n.saturating_sub(1) };
            return (0..m).map(|i| (i * 3 + 1, ((i + 1) % n) * 3 + 1)).collect();
        }
        let Some(paths) = paths(&self.shape) else { return vec![] };
        let mut start = 0;
        let mut out = Vec::new();
        for p in paths {
            let n = p.points.len();
            let m = if p.closed { n } else { n.saturating_sub(1) };
            out.extend((0..m).map(|i| (start + i, start + (i + 1) % n)));
            start += n;
        }
        out
    }

    fn segment_distance(&self, p: Pt, seg_a: usize, seg_b: usize) -> f64 {
        if let Shape::Spline(s) = &self.shape {
            let si_a = seg_a / 3;
            let si_b = seg_b / 3;
            if si_a >= s.nodes.len() || si_b >= s.nodes.len() {
                return f64::MAX;
            }
            let a = &s.nodes[si_a];
            let b = &s.nodes[si_b];
            let mut prev = a.pos;
            let steps = 20;
            let mut best = f64::MAX;
            for i in 1..=steps {
                let t = i as f64 / steps as f64;
                let u = 1.0 - t;
                let (u2, t2) = (u * u, t * t);
                let (u3, t3) = (u2 * u, t2 * t);
                let cur = [
                    u3 * a.pos[0] + 3.0 * u2 * t * a.cp_out[0] + 3.0 * u * t2 * b.cp_in[0] + t3 * b.pos[0],
                    u3 * a.pos[1] + 3.0 * u2 * t * a.cp_out[1] + 3.0 * u * t2 * b.cp_in[1] + t3 * b.pos[1],
                ];
                let d = dist_to_segment(p, prev, cur);
                if d < best { best = d; }
                prev = cur;
            }
            return best;
        }
        let Some(nodes) = self.nodes() else { return f64::MAX };
        if seg_a >= nodes.len() || seg_b >= nodes.len() { return f64::MAX; }
        dist_to_segment(p, nodes[seg_a], nodes[seg_b])
    }

    fn with_node(&self, index: usize, p: Pt) -> Self {
        if let Shape::Spline(s) = &self.shape {
            let si = index / 3;
            let sub = index % 3;
            if si < s.nodes.len() {
                let mut nodes = s.nodes.clone();
                match sub {
                    1 => {
                        // move the position: shift both handles by the same delta
                        let old = nodes[si].pos;
                        let dx = p[0] - old[0];
                        let dy = p[1] - old[1];
                        nodes[si].pos = p;
                        nodes[si].cp_in = [nodes[si].cp_in[0] + dx, nodes[si].cp_in[1] + dy];
                        nodes[si].cp_out = [nodes[si].cp_out[0] + dx, nodes[si].cp_out[1] + dy];
                    }
                    0 => {
                        // move cp_in; mirror cp_out on smooth nodes
                        nodes[si].cp_in = p;
                        if nodes[si].smooth {
                            let pos = nodes[si].pos;
                            let dx = pos[0] - p[0];
                            let dy = pos[1] - p[1];
                            let len_in = (dx * dx + dy * dy).sqrt();
                            let old_out = nodes[si].cp_out;
                            let len_out = ((old_out[0] - pos[0]).powi(2) + (old_out[1] - pos[1]).powi(2)).sqrt();
                            if len_in > 1e-12 {
                                nodes[si].cp_out = [pos[0] + dx / len_in * len_out, pos[1] + dy / len_in * len_out];
                            }
                        }
                    }
                    _ => {
                        // move cp_out; mirror cp_in on smooth nodes
                        nodes[si].cp_out = p;
                        if nodes[si].smooth {
                            let pos = nodes[si].pos;
                            let dx = pos[0] - p[0];
                            let dy = pos[1] - p[1];
                            let len_out = (dx * dx + dy * dy).sqrt();
                            let old_in = nodes[si].cp_in;
                            let len_in = ((old_in[0] - pos[0]).powi(2) + (old_in[1] - pos[1]).powi(2)).sqrt();
                            if len_out > 1e-12 {
                                nodes[si].cp_in = [pos[0] + dx / len_out * len_in, pos[1] + dy / len_out * len_in];
                            }
                        }
                    }
                }
                return Item { shape: Spline::new(nodes, s.closed).into(), ..self.clone() };
            }
        }
        let shape = with_paths(&self.shape, |list| {
            let Some((pi, ni)) = Compound::new(list.clone()).locate(index) else { return false };
            list[pi].points[ni] = p;
            true
        });
        Item { shape: shape.unwrap_or_else(|| self.shape.clone()), ..self.clone() }
    }

    fn with_inserted_node(&self, after: usize, p: Pt) -> Self {
        if let Shape::Spline(s) = &self.shape {
            let si = after / 3;
            if si < s.nodes.len() {
                let mut nodes = s.nodes.clone();
                nodes.insert(si + 1, SplineNode::smooth(p, p, p));
                let mut sp = Spline::new(nodes, s.closed);
                recompute_smooth_handles(&mut sp, si + 1);
                return Item { shape: sp.into(), ..self.clone() };
            }
        }
        let shape = with_paths(&self.shape, |list| {
            let Some((pi, ni)) = Compound::new(list.clone()).locate(after) else { return false };
            list[pi].points.insert(ni + 1, p);
            list[pi].node_inserted(ni);
            true
        });
        Item { shape: shape.unwrap_or_else(|| self.shape.clone()), ..self.clone() }
    }

    fn without_node(&self, index: usize) -> Option<Self> {
        if let Shape::Spline(s) = &self.shape {
            if index % 3 != 1 {
                return None;
            }
            let si = index / 3;
            if s.nodes.len() <= s.min_nodes() || si >= s.nodes.len() {
                return None;
            }
            let mut nodes = s.nodes.clone();
            nodes.remove(si);
            return Some(Item { shape: Spline::new(nodes, s.closed).into(), ..self.clone() });
        }
        let shape = with_paths(&self.shape, |list| {
            let Some((pi, ni)) = Compound::new(list.clone()).locate(index) else { return false };
            if list[pi].points.len() <= list[pi].min_nodes() {
                return false;
            }
            list[pi].points.remove(ni);
            list[pi].node_removed(ni);
            true
        })?;
        Some(Item { shape, ..self.clone() })
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn bound_sizes_follow_renames_and_are_released_on_delete() {
        let mut item = Item::new(Guid::from(1), Rect::new([0.0, 0.0], 20.0, 10.0));
        item.bound.push((Dim::Width, "breite - 2*rand".into()));
        item.bound.push((Dim::Height, "hoehe".into()));
        assert!(item.rename_variable("rand", "rahmen"));
        assert_eq!(item.bound[0].1, "breite - 2*rahmen");
        assert!(!item.rename_variable("nix", "x"));
        assert!(item.release_variable("hoehe"));
        assert_eq!(item.bound.len(), 1, "only the size using the deleted variable is released");
    }

    use super::*;
    use crate::forms::{Circle, Rect, Text};
    use crate::{Editor, Started, Tool, View};

    const VIEW: View = View { tolerance: 1.0, handle_pad: 0.0 };

    #[test]
    fn hit_outline_inside_and_holes() {
        let ring = Item::new(
            Guid::from(1),
            Compound::new(vec![
                Path::new(vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]], true),
                Path::new(vec![[3.0, 3.0], [7.0, 3.0], [7.0, 7.0], [3.0, 7.0]], true),
            ]),
        );
        assert!(!ring.hit([1.5, 1.5], 0.1), "inside is not the line");
        assert!(ring.contains([1.5, 1.5]), "but it is inside");
        assert!(!ring.contains([5.0, 5.0]), "inside the hole");
        assert!(ring.hit([5.0, 3.05], 0.1), "on the hole's edge");
        assert!(ring.hit([10.05, 5.0], 0.1), "on the outer edge");
        assert!(Item::new(Guid::from(2), Text::new([0.0, 0.0], "I I", 10.0)).hit([0.0, 0.0], 0.1), "text box");
    }

    #[test]
    fn snap_points_per_class() {
        let kinds = |i: &Item, k: SnapKind| i.snap_points().iter().filter(|(_, kk)| *kk == k).count();
        let rect = Item::new(Guid::from(1), Rect::new([5.0, 5.0], 10.0, 4.0));
        assert_eq!((kinds(&rect, SnapKind::Centre), kinds(&rect, SnapKind::Node), kinds(&rect, SnapKind::MidPoint)), (1, 4, 4));
        let circle = Item::new(Guid::from(2), Circle::new([1.0, 2.0], 3.0));
        assert_eq!(circle.snap_points(), vec![([1.0, 2.0], SnapKind::Centre)]);
        let open = Item::new(Guid::from(3), Path::new(vec![[0.0, 0.0], [4.0, 0.0], [4.0, 2.0]], false));
        assert_eq!((kinds(&open, SnapKind::Node), kinds(&open, SnapKind::MidPoint), kinds(&open, SnapKind::Centre)), (3, 2, 0));
    }

    #[test]
    fn centre_mark_is_the_circle_centre_for_an_arc() {
        use crate::forms::Arc;
        use std::f64::consts::FRAC_PI_2;
        // a quarter arc in the first quadrant: its bounds middle is not the circle centre
        let arc = Item::new(Guid::from(1), Arc::new([0.0, 0.0], 10.0, 0.0, FRAC_PI_2));
        let (lo, hi) = arc.bounds().unwrap();
        let box_mid = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
        assert!(box_mid != [0.0, 0.0], "the box middle differs from the circle centre");
        assert_eq!(arc.centre_point(), Some([0.0, 0.0]), "the mark sits on the circle centre");
        // other shapes keep the box middle
        let rect = Item::new(Guid::from(2), Rect::new([5.0, 5.0], 10.0, 4.0));
        assert_eq!(rect.centre_point(), Some([5.0, 5.0]));
    }

    #[test]
    fn an_arc_centre_is_a_move_snap_target() {
        use crate::editor::Editor;
        use crate::forms::Arc;
        use std::f64::consts::FRAC_PI_2;
        // a resting arc whose circle centre sits outside its bounding box
        let arc = Item::new(Guid::from(1), Arc::new([0.0, 0.0], 10.0, 0.0, FRAC_PI_2));
        let rect = Item::new(Guid::from(2), Rect::new([50.0, 50.0], 4.0, 4.0));
        let shapes = vec![arc, rect];
        // moving the rect (skip id 2): the arc's circle centre is among the snap targets
        let targets = Editor::<Item>::move_targets(&shapes, &[Guid::from(2)]);
        assert!(
            targets.iter().any(|(p, k)| *k == SnapKind::Centre && (p[0]).abs() < 1e-6 && (p[1]).abs() < 1e-6),
            "the arc's circle centre [0,0] is a move-snap target: {targets:?}"
        );
    }

    fn dots(n: u64) -> Vec<Item> {
        (1..=n).map(|id| Item::new(Guid::from(id), Circle::new([id as f64 * 10.0, 0.0], 2.0))).collect()
    }

    #[test]
    fn resizing_an_arc_keeps_it_an_arc_never_an_ellipse() {
        use crate::editor::Editor;
        use crate::forms::Arc;
        use crate::{Handle, Tool};
        use std::f64::consts::FRAC_PI_2;
        // an arc keeps its proportions: a side handle grows it evenly (radius changes), so it can
        // never be stretched into an ellipse — that is why the handles no longer morph it
        let arc = Item::new(Guid::from(1), Arc::new([0.0, 0.0], 10.0, 0.0, FRAC_PI_2));
        assert!(arc.keeps_proportions(), "an arc keeps proportions");
        let mut items = vec![arc];
        let mut ed = Editor::default();
        ed.selection = vec![Guid::from(1)];
        // press the right-edge handle and drag it outward (a non-uniform pull if it were free)
        let (lo, hi) = items[0].bounds().unwrap();
        let right = crate::handle_point(lo, hi, VIEW.handle_pad, Handle::Right);
        assert!(matches!(ed.press(&items, right, VIEW, Tool::Select, false), crate::Started::Resize(_)));
        ed.drag(&mut items, [right[0] + 10.0, right[1]], false);
        assert!(matches!(items[0].shape, Shape::Arc(_)), "still an arc after a side-handle drag: {:?}", items[0].shape);
    }


    #[test]
    fn a_click_on_a_member_picks_the_whole_group() {
        let mut items = dots(4);
        assert!(group_items(&mut items, &[Guid::from(1), Guid::from(2)], Guid::from(100)));
        let mut ed = Editor::default();
        assert!(matches!(ed.press(&items, [20.0, 2.0], VIEW, Tool::Select, false), Started::Move));
        ed.release(&items);
        let mut picked = ed.selection.clone();
        picked.sort();
        assert_eq!(picked, vec![Guid::from(1), Guid::from(2)], "one member brings the other");

        // a shape of its own is picked alone, and a band picks a group when it takes one member
        assert!(matches!(ed.press(&items, [30.0, 2.0], VIEW, Tool::Select, false), Started::Move));
        ed.release(&items);
        assert_eq!(ed.selection, vec![Guid::from(3)]);
        ed.press(&items, [5.0, 20.0], VIEW, Tool::Select, false);
        ed.drag(&mut items, [15.0, -5.0], false);
        ed.release(&items);
        let mut picked = ed.selection.clone();
        picked.sort();
        assert_eq!(picked, vec![Guid::from(1), Guid::from(2)]);

        // shift-click on a member of the selected group takes the whole group out again
        assert!(matches!(ed.press(&items, [10.0, 2.0], VIEW, Tool::Select, true), Started::Move));
        ed.release(&items);
        assert!(ed.selection.is_empty());
    }

    #[test]
    fn a_click_on_one_of_several_selected_shapes_picks_that_one_alone() {
        let mut items = dots(3);
        let mut ed = Editor::default();
        ed.selection = vec![Guid::from(1), Guid::from(2), Guid::from(3)];
        ed.press(&items, [10.0, 2.0], VIEW, Tool::Select, false);
        ed.release(&items);
        assert_eq!(ed.selection, vec![Guid::from(1)], "a click without moving narrows the selection");

        // dragging one of several selected shapes still moves them all and keeps the selection
        ed.selection = vec![Guid::from(1), Guid::from(2), Guid::from(3)];
        ed.press(&items, [10.0, 2.0], VIEW, Tool::Select, false);
        ed.drag(&mut items, [15.0, 2.0], false);
        ed.release(&items);
        assert_eq!(ed.selection, vec![Guid::from(1), Guid::from(2), Guid::from(3)]);

        // in a group the click narrows to the group
        let mut items = dots(3);
        group_items(&mut items, &[Guid::from(1), Guid::from(2)], Guid::from(100));
        ed.selection = vec![Guid::from(1), Guid::from(2), Guid::from(3)];
        ed.press(&items, [10.0, 2.0], VIEW, Tool::Select, false);
        ed.release(&items);
        ed.selection.sort();
        assert_eq!(ed.selection, vec![Guid::from(1), Guid::from(2)]);

        // a shift-click still adds and removes
        ed.press(&items, [30.0, 2.0], VIEW, Tool::Select, true);
        ed.release(&items);
        ed.selection.sort();
        assert_eq!(ed.selection, vec![Guid::from(1), Guid::from(2), Guid::from(3)]);
    }

    #[test]
    fn groups_nest_and_ungroup_one_level_at_a_time() {
        let mut items = dots(4);
        assert!(group_items(&mut items, &[Guid::from(1), Guid::from(2)], Guid::from(100)));
        // the group and a loose shape make a bigger group
        assert!(group_items(&mut items, &[Guid::from(1), Guid::from(3)], Guid::from(200)));
        assert_eq!(items[0].groups, vec![Guid::from(100), Guid::from(200)]);
        assert_eq!(items[1].groups, vec![Guid::from(100), Guid::from(200)], "the rest of the group came along");
        assert_eq!(items[2].groups, vec![Guid::from(200)]);
        assert!(items[3].groups.is_empty());
        // one group already: nothing to do
        assert!(!group_items(&mut items, &[Guid::from(1), Guid::from(2), Guid::from(3)], Guid::from(300)));
        assert!(!group_items(&mut items, &[Guid::from(4)], Guid::from(300)), "one shape alone");

        assert!(ungroup_items(&mut items, &[Guid::from(3)]));
        assert_eq!((items[0].groups.clone(), items[1].groups.clone(), items[2].groups.clone()), (vec![Guid::from(100)], vec![Guid::from(100)], vec![]));
        assert!(ungroup_items(&mut items, &[Guid::from(1)]));
        assert!(items.iter().all(|i| i.groups.is_empty()));
        assert!(!ungroup_items(&mut items, &[Guid::from(1), Guid::from(2), Guid::from(3)]), "nothing left to ungroup");
    }

    #[test]
    fn grouping_needs_two_things_and_ungrouping_takes_every_selected_group_apart() {
        let mut items = dots(5);
        assert!(!can_group(&items, &[Guid::from(1)]), "one shape");
        assert!(can_group(&items, &[Guid::from(1), Guid::from(2)]));
        group_items(&mut items, &[Guid::from(1), Guid::from(2)], Guid::from(100));
        group_items(&mut items, &[Guid::from(3), Guid::from(4)], Guid::from(200));
        assert!(!can_group(&items, &[Guid::from(1), Guid::from(2)]), "a whole group is one thing");
        assert!(!can_group(&items, &[Guid::from(1), Guid::from(2), Guid::from(99)]), "an id that is not there counts for nothing");
        assert!(can_group(&items, &[Guid::from(1), Guid::from(2), Guid::from(5)]), "a group and a shape");
        assert!(can_group(&items, &[Guid::from(1), Guid::from(3)]), "two groups");

        // two groups selected: both are dissolved, the shape outside any group is left as it is
        assert!(ungroup_items(&mut items, &[Guid::from(1), Guid::from(2), Guid::from(3), Guid::from(4), Guid::from(5)]));
        assert!(items.iter().all(|i| i.groups.is_empty()));
    }

    #[test]
    fn compound_nodes_span_paths() {
        let mut items = vec![Item::new(
            Guid::from(1),
            Compound::new(vec![Path::new(vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]], true), Path::new(vec![[5.0, 5.0], [6.0, 5.0]], false)]),
        )];
        assert_eq!(items[0].nodes().unwrap().len(), 5);
        assert_eq!(items[0].segments(), vec![(0, 1), (1, 2), (2, 0), (3, 4)]);
        let moved = items[0].with_node(4, [9.0, 9.0]);
        assert_eq!(moved.nodes().unwrap()[4], [9.0, 9.0]);
        // the triangle can't lose a corner, the open path can't lose its last two
        assert!(items[0].without_node(0).is_none());
        assert!(items[0].without_node(3).is_none());

        let mut ed = Editor::default();
        ed.selection = vec![Guid::from(1)];
        assert!(ed.insert_node(&mut items, [5.5, 5.0], VIEW));
        assert_eq!(items[0].nodes().unwrap().len(), 6);
        assert!(ed.delete_active_node(&mut items));
        assert_eq!(items[0].nodes().unwrap().len(), 5);
    }

    #[test]
    fn selected_decoration_grips_per_class() {
        use crate::forms::{Circle, GripKind};
        use crate::Outcome;
        let mut items = vec![Item::new(Guid::from(1), Rect::new([0.0, 0.0], 20.0, 10.0)), Item::new(Guid::from(2), Circle::new([50.0, 0.0], 10.0))];
        let mut ed = Editor::default();
        assert!(ed.grips(&items).is_empty(), "nothing selected, no grips");

        // the rectangle's corner-radius grip: drag it 3 mm further in along the diagonal
        ed.selection = vec![Guid::from(1)];
        let g = ed.grips(&items)[0];
        assert_eq!(g.kind, GripKind::CornerRadius);
        assert_eq!(ed.press(&items, g.at, VIEW, Tool::Select, false), Started::Grip(GripKind::CornerRadius));
        ed.drag(&mut items, [g.at[0] - 3.0, g.at[1] - 3.0], false);
        assert_eq!(ed.release(&items), Outcome::Reshaped);
        let Shape::Rect(r) = &items[0].shape else { panic!("still a rectangle") };
        assert!((r.corner_radius - 3.0).abs() < 1e-9, "radius {}", r.corner_radius);
        assert_eq!((r.width, r.height), (20.0, 10.0), "size untouched");
        // and the grip moved with the radius
        assert!((ed.grips(&items)[0].at[0] - (g.at[0] - 3.0)).abs() < 1e-9);

        // a circle has no extra handle
        ed.selection = vec![Guid::from(2)];
        assert!(ed.grips(&items).is_empty());

        // two selected shapes, or the rotate mode: no grips
        ed.selection = vec![Guid::from(1), Guid::from(2)];
        assert!(ed.grips(&items).is_empty());
        ed.selection = vec![Guid::from(2)];
        ed.rotate_mode = true;
        assert!(ed.grips(&items).is_empty());
    }

    #[test]
    fn a_size_tied_to_a_formula_cannot_be_dragged() {
        // width is bound: the side handles do nothing, the top/bottom ones still work, and a
        // corner only moves the free direction
        let mut rect = Item::new(Guid::from(1), Rect::new([5.0, 5.0], 10.0, 10.0));
        rect.bound.push((Dim::Width, "breite".into()));
        assert_eq!(rect.locked_axes(), (true, false));
        let mut items = vec![rect];
        let mut ed = Editor::default();
        ed.selection = vec![Guid::from(1)];
        assert_eq!(ed.locked_axes(&items), (true, false));

        assert_eq!(ed.press(&items, [0.0, 5.0], VIEW, Tool::Select, false), Started::Nothing, "left handle is inert");
        assert_eq!(ed.press(&items, [10.0, 5.0], VIEW, Tool::Select, false), Started::Nothing, "right handle too");

        assert!(matches!(ed.press(&items, [5.0, 10.0], VIEW, Tool::Select, false), Started::Resize(_)), "top handle works");
        ed.drag(&mut items, [5.0, 14.0], false);
        ed.release(&items);
        let Shape::Rect(r) = &items[0].shape else { panic!("still a rectangle") };
        assert_eq!((r.width, r.height), (10.0, 14.0));

        // the top-right corner: the height follows the pointer, the width stays
        assert!(matches!(ed.press(&items, [10.0, 14.0], VIEW, Tool::Select, false), Started::Resize(_)));
        ed.drag(&mut items, [20.0, 19.0], false);
        ed.release(&items);
        let Shape::Rect(r) = &items[0].shape else { panic!("still a rectangle") };
        assert_eq!(r.width, 10.0, "width is locked");
        assert!(r.height > 14.0, "height still moves: {}", r.height);

        // one number that sizes the whole shape locks both directions
        let mut circle = Item::new(Guid::from(2), Circle::new([0.0, 0.0], 3.0));
        circle.bound.push((Dim::Diameter, "d".into()));
        assert_eq!(circle.locked_axes(), (true, true));
        // a quarter turn swaps the sides: "width" now runs up the page
        let mut turned = Item::new(Guid::from(3), Rect { rotation: 90.0, ..Rect::new([0.0, 0.0], 10.0, 4.0) });
        turned.bound.push((Dim::Width, "b".into()));
        assert_eq!(turned.locked_axes(), (false, true));
        // free shapes are not locked
        assert_eq!(Item::new(Guid::from(4), Rect::new([0.0, 0.0], 1.0, 1.0)).locked_axes(), (false, false));
    }


    #[test]
    fn editor_resizes_real_shapes_from_the_left() {
        let mut items = vec![Item::new(Guid::from(1), Rect::new([5.0, 5.0], 10.0, 10.0)), Item::new(Guid::from(2), Circle::new([50.0, 50.0], 2.0))];
        let mut ed = Editor::default();
        ed.selection = vec![Guid::from(1)];
        assert!(matches!(ed.press(&items, [0.0, 5.0], VIEW, Tool::Select, false), Started::Resize(_)));
        ed.drag(&mut items, [-10.0, 5.0], false);
        ed.release(&items);
        let Shape::Rect(r) = &items[0].shape else { panic!("still a rectangle") };
        assert_eq!((r.width, r.height, r.center), (20.0, 10.0, [0.0, 5.0]));
        assert_eq!(items[1].shape, Shape::Circle(Circle::new([50.0, 50.0], 2.0)), "unselected shape untouched");
    }

    #[test]
    fn each_class_chooses_how_its_selection_shows() {
        use crate::forms::{Circle, Ellipse, Polygon};
        use crate::{handle_point, Handle, Outcome, SelectionStyle};
        let items = vec![
            Item::new(Guid::from(1), Rect::new([0.0, 0.0], 20.0, 10.0)),
            Item::new(Guid::from(2), Circle::new([50.0, 0.0], 8.0)),
            Item::new(Guid::from(3), Ellipse::new([100.0, 0.0], 9.0, 4.0)),
            Item::new(Guid::from(4), Path::new(vec![[0.0, 40.0], [30.0, 50.0]], false)),
            Item::new(Guid::from(5), Path::new(vec![[0.0, 80.0], [30.0, 80.0], [30.0, 100.0]], false)),
            Item::new(Guid::from(6), Polygon::new([100.0, 80.0], 8.0, 6)),
            Item::new(Guid::from(7), crate::Text::new([0.0, 150.0], "Ab", 10.0)),
        ];
        let style = |ids: &[Guid]| {
            let mut ed = Editor::default();
            ed.selection = ids.to_vec();
            ed.style(&items)
        };
        assert_eq!(style(&[Guid::from(1)]), SelectionStyle::Box);
        assert_eq!(style(&[Guid::from(2)]), SelectionStyle::Ring);
        assert_eq!(style(&[Guid::from(3)]), SelectionStyle::Ring);
        assert_eq!(style(&[Guid::from(4)]), SelectionStyle::Polyline, "a straight line");
        assert_eq!(style(&[Guid::from(5)]), SelectionStyle::Polyline, "an open vector of three nodes");
        assert_eq!(style(&[Guid::from(6)]), SelectionStyle::Box);
        assert_eq!(style(&[Guid::from(2), Guid::from(4)]), SelectionStyle::Box, "several shapes: the box");
        assert_eq!(style(&[Guid::from(7)]), SelectionStyle::Corners);

        // a text answers only at its corners
        let mut ed = Editor::default();
        ed.selection = vec![Guid::from(7)];
        assert_eq!(ed.visible_handles(&items), [Handle::TopLeft, Handle::TopRight, Handle::BottomRight, Handle::BottomLeft]);

        // a ring answers only on its four sides, a line has no box handles but a handle per node
        let mut ed = Editor::default();
        ed.selection = vec![Guid::from(2)];
        assert_eq!(ed.visible_handles(&items).len(), 4);
        let corner = handle_point([42.0, -8.0], [58.0, 8.0], VIEW.handle_pad, Handle::TopRight);
        assert!(ed.handle_under(&items, corner, VIEW).is_none(), "the corner of a circle's box does nothing");
        let side = handle_point([42.0, -8.0], [58.0, 8.0], VIEW.handle_pad, Handle::Right);
        assert_eq!(ed.handle_under(&items, side, VIEW), Some(Handle::Right));

        let mut items = items;
        ed.selection = vec![Guid::from(4)];
        assert!(ed.visible_handles(&items).is_empty());
        assert_eq!(ed.node_handles(&items).len(), 2);
        // pressing on the end starts moving that end; the other stays
        assert_eq!(ed.press(&items, [30.0, 50.0], VIEW, Tool::Select, false), Started::Node);
        ed.drag(&mut items, [34.0, 56.0], false);
        assert_eq!(ed.release(&items), Outcome::NodeMoved);
        assert_eq!(items[3].nodes().unwrap(), vec![[0.0, 40.0], [34.0, 56.0]]);
        // a circle stays a circle when a side handle is dragged
        let mut circles = vec![Item::new(Guid::from(1), Circle::new([0.0, 0.0], 8.0))];
        let mut ed2 = Editor::default();
        ed2.selection = vec![Guid::from(1)];
        assert_eq!(ed2.press(&circles, [8.0 + VIEW.handle_pad, 0.0], VIEW, Tool::Select, false), Started::Resize(Handle::Right));
        ed2.drag(&mut circles, [8.0 + VIEW.handle_pad + 4.0, 0.0], false);
        ed2.release(&circles);
        let Shape::Circle(c) = &circles[0].shape else { panic!("still a circle, not an ellipse") };
        assert!((c.radius - 10.0).abs() < 1e-6, "radius {}", c.radius);
        // the middle of the line moves the whole line
        assert_eq!(ed.press(&items, [17.0, 48.0], VIEW, Tool::Select, false), Started::Move);
    }

    #[test]
    fn a_poured_text_turned_into_curves_keeps_its_bent_letters() {
        use crate::Text;
        let mut text = Item::new(Guid::from(1), Text::new([50.0, 50.0], "Hallo", 20.0));
        let bent: Vec<Contour> = text.shape.contours().into_iter().map(|c| Contour { pts: c.pts.iter().map(|p| [p[0], p[1] + p[0] * 0.1]).collect(), closed: c.closed }).collect();
        text.fitted = Some(bent.clone());
        text.resizable = false;
        assert!(text.bake_fitted());
        assert_eq!((text.shape.contours(), text.fitted.is_none(), text.resizable), (bent, true, true));
        assert!(!text.bake_fitted(), "nothing more to bake");
    }

    #[test]
    fn a_poured_text_can_be_moved_but_not_resized_into_curves() {
        use crate::{handle_point, Handle, Outcome, SelectionStyle, Text};
        // a text with poured letters on its `fitted` (as the app puts there while it fills an
        // outline): it shows as driven
        let mut text = Item::new(Guid::from(1), Text::new([50.0, 50.0], "Hallo", 20.0));
        text.fitted = Some(text.shape.contours());
        // the app marks a poured text as driven (not resizable); the style follows that one flag
        text.resizable = false;
        let mut items = vec![text];
        let mut ed = Editor::default();
        ed.selection = vec![Guid::from(1)];
        assert_eq!(ed.style(&items), SelectionStyle::Driven);
        assert!(ed.visible_handles(&items).is_empty(), "a driven shape shows no resize handles");
        let (lo, hi) = items[0].bounds().unwrap();
        // pressing where a resize corner would be does not resize — it moves the whole (or selects)
        let corner = handle_point(lo, hi, VIEW.handle_pad, Handle::TopRight);
        assert!(ed.handle_under(&items, corner, VIEW).is_none());
        assert!(!matches!(ed.press(&items, corner, VIEW, Tool::Select, false), Started::Resize(_)), "no resize on a poured text");
        // and the shape is still a text afterwards, not baked into curves
        assert!(matches!(items[0].shape, Shape::Text(_)), "still a text");
        // selected, it can be moved by its centre mark (the move handle) and stays a text
        ed.selection = vec![Guid::from(1)];
        let centre = items[0].centre_point().unwrap();
        assert_eq!(ed.press(&items, centre, VIEW, Tool::Select, false), Started::Move);
        ed.drag(&mut items, [centre[0] + 10.0, centre[1]], false);
        assert_eq!(ed.release(&items), Outcome::Moved);
        assert!(matches!(items[0].shape, Shape::Text(_)), "still a text after moving");
    }

    #[test]
    fn an_open_spline_is_selected_like_a_polyline_its_points_drag_with_their_handles() {
        use crate::{Outcome, SelectionStyle};
        let s = Spline::from_points(&[[0.0, 0.0], [40.0, 20.0], [80.0, 0.0]], false);
        let mut items = vec![Item::new(Guid::from(1), s)];
        let mut ed = Editor::default();
        ed.selection = vec![Guid::from(1)];
        assert_eq!(ed.style(&items), SelectionStyle::Polyline);
        assert!(ed.visible_handles(&items).is_empty(), "no box handles");
        let handles: Vec<Pt> = ed.node_handles(&items).into_iter().map(|(_, _, at)| at).collect();
        assert_eq!(handles, vec![[0.0, 0.0], [40.0, 20.0], [80.0, 0.0]], "a handle on every point, none on the curve handles");

        // the middle point drags freely and takes its curve handles along
        let before = if let Shape::Spline(s) = &items[0].shape { s.nodes[1] } else { unreachable!() };
        assert_eq!(ed.press(&items, [40.0, 20.0], VIEW, Tool::Select, false), Started::Node);
        ed.drag(&mut items, [45.0, 30.0], false);
        assert_eq!(ed.release(&items), Outcome::NodeMoved);
        let Shape::Spline(after) = &items[0].shape else { panic!("still a spline") };
        assert_eq!(after.nodes[1].pos, [45.0, 30.0]);
        assert_eq!(after.nodes[1].cp_in, [before.cp_in[0] + 5.0, before.cp_in[1] + 10.0], "the handle went along");

        // a second click on the selected spline turns to rotating, as for every shape
        ed.active_node = None;
        let mut rotating = Editor::<Item>::default();
        rotating.selection = vec![Guid::from(1)];
        rotating.rotate_mode = true;
        assert_eq!(rotating.style(&items), SelectionStyle::Box);

        // a closed spline keeps the box
        items[0] = Item::new(Guid::from(1), Spline::from_points(&[[0.0, 0.0], [40.0, 20.0], [80.0, 0.0]], true));
        assert_eq!(ed.style(&items), SelectionStyle::Box);
    }

    #[test]
    fn a_slot_is_edited_exactly_like_a_polyline() {
        use crate::{Outcome, SelectionStyle, Slot};
        // a slot drawn as an L-shaped centre-line, radius 5
        let mut items = vec![Item::new(Guid::from(1), Slot::new(vec![[0.0, 0.0], [40.0, 0.0], [40.0, 30.0]], 5.0))];
        let mut ed = Editor::default();
        ed.selection = vec![Guid::from(1)];
        // it selects as a polyline: node handles, no box, no width/height dimension
        assert_eq!(ed.style(&items), SelectionStyle::Polyline);
        assert_eq!(ed.node_handles(&items).len(), 3, "a handle on every centre-line node");
        // it shows its radius (so it can be typed after drawing), not a width/height box
        let dims = items[0].shape.dimensions();
        assert!(matches!(dims.as_slice(), [(crate::Dim::Radius, r)] if (*r - 5.0).abs() < 1e-9), "one radius dimension: {dims:?}");
        // dragging a node moves just that node of the centre-line; the slot stays a slot
        assert_eq!(ed.press(&items, [40.0, 30.0], VIEW, Tool::Select, false), Started::Node);
        ed.drag(&mut items, [48.0, 36.0], false);
        assert_eq!(ed.release(&items), Outcome::NodeMoved);
        let Shape::Slot(s) = &items[0].shape else { panic!("still a slot") };
        assert_eq!(s.line.points, vec![[0.0, 0.0], [40.0, 0.0], [48.0, 36.0]], "the centre-line node moved");
        assert_eq!(s.radius, 5.0, "the radius is kept");
        // its milled outline is the swept capsule (closed), not the bare line
        assert!(items[0].shape.contours().iter().all(|c| c.closed), "the slot mills as a closed outline");
    }

    #[test]
    fn an_open_polyline_is_edited_node_by_node_and_segment_by_segment() {
        use crate::{Outcome, SelectionStyle};
        // an L: (0,0) → (40,0) → (40,30); open, so it shows its nodes, not a box
        let mut items = vec![Item::new(Guid::from(1), Path::new(vec![[0.0, 0.0], [40.0, 0.0], [40.0, 30.0]], false))];
        let mut ed = Editor::default();
        ed.selection = vec![Guid::from(1)];
        assert_eq!(ed.style(&items), SelectionStyle::Polyline);
        assert!(ed.visible_handles(&items).is_empty(), "no box handles");
        assert_eq!(ed.node_handles(&items).len(), 3, "a handle on every node");
        assert!(items[0].shape.decoration().is_empty(), "no width/height for an open polyline");

        // a node drags freely, in any direction; the others stay
        assert_eq!(ed.press(&items, [40.0, 30.0], VIEW, Tool::Select, false), Started::Node);
        ed.drag(&mut items, [47.0, 36.0], false);
        assert_eq!(ed.release(&items), Outcome::NodeMoved);
        assert_eq!(items[0].nodes().unwrap(), vec![[0.0, 0.0], [40.0, 0.0], [47.0, 36.0]]);

        // the bottom segment drags parallel to itself: up moves it, sideways is ignored; its free
        // start goes straight up, its other end slides along the neighbour, which keeps its angle
        assert_eq!(ed.press(&items, [12.0, 0.0], VIEW, Tool::Select, false), Started::Segment);
        assert_eq!(ed.active_segment, Some((Guid::from(1), 0)), "the segment is picked");
        assert_eq!(ed.active_node, None, "a node and a segment are never picked at once");
        ed.drag(&mut items, [25.0, 5.0], false);
        assert_eq!(ed.release(&items), Outcome::NodeMoved);
        let n = items[0].nodes().unwrap();
        assert_eq!(n[0], [0.0, 5.0], "the free start went straight up");
        assert_eq!(n[2], [47.0, 36.0], "the neighbour's far node stays");
        assert!((n[1][1] - 5.0).abs() < 1e-9, "the segment stayed level, now at y = 5");
        let turn = |p: Pt, q: Pt| (q[1] - p[1]).atan2(q[0] - p[0]);
        assert!((turn(n[1], n[2]) - turn([40.0, 0.0], [47.0, 36.0])).abs() < 1e-9, "the neighbour kept its angle");

        // a click on the picked segment without moving turns the whole to rotating, as a second
        // click does on any shape; a click on the segment while rotating picks it again
        assert_eq!(ed.press(&items, [20.0, 5.0], VIEW, Tool::Select, false), Started::Segment);
        assert_eq!(ed.release(&items), Outcome::Selected);
        assert!(ed.rotate_mode && ed.active_segment.is_none(), "rotating the whole");
        assert_eq!(ed.style(&items), crate::SelectionStyle::Box, "the box with its rotate handle");
        assert_eq!(ed.press(&items, [20.0, 5.0], VIEW, Tool::Select, false), Started::Move);
        assert_eq!(ed.release(&items), Outcome::Selected);
        assert!(!ed.rotate_mode && ed.active_segment == Some((Guid::from(1), 0)), "the segment is picked again");
        // an arrow key across it moves it across; along it does nothing
        assert!(ed.nudge(&mut items, Tool::Select, 0.0, 1.0));
        assert!(!ed.nudge(&mut items, Tool::Select, 1.0, 0.0), "a segment never slides along itself");
        assert_eq!(items[0].nodes().unwrap()[0], [0.0, 6.0]);

        // the centre mark moves the whole polyline
        let c = ed.centre_mark(&items).unwrap();
        assert_eq!(ed.press(&items, c, VIEW, Tool::Select, false), Started::Move);
        ed.drag(&mut items, [c[0] + 10.0, c[1]], false);
        assert_eq!(ed.release(&items), Outcome::Moved);
        assert_eq!(items[0].nodes().unwrap()[0], [10.0, 6.0], "every node went along");
        assert_eq!(ed.active_segment, None, "moving the whole lets the picked segment go");
    }

    #[test]
    fn moving_a_segment_parallel_keeps_every_angle() {
        // a U: (0,30) ↓ (0,0) → (40,0) ↑ (40,30), plus a slanted tail (40,30) → (60,50)
        let u = |pts: Vec<Pt>| Item::new(Guid::from(1), Path::new(pts, false));
        let mut items = vec![u(vec![[0.0, 30.0], [0.0, 0.0], [40.0, 0.0], [40.0, 30.0], [60.0, 50.0]])];
        let angles = |it: &Item| it.nodes().unwrap().windows(2).map(|w| (w[1][1] - w[0][1]).atan2(w[1][0] - w[0][0])).collect::<Vec<f64>>();
        let before = angles(&items[0]);
        let mut ed = Editor::default();
        // nothing selected yet: a drag on a segment picks that segment and moves it alone
        // the bottom goes down by 10: the two uprights get longer, nothing turns
        assert_eq!(ed.press(&items, [20.0, 0.0], VIEW, Tool::Select, false), Started::Segment);
        ed.drag(&mut items, [20.0, -10.0], false);
        ed.release(&items);
        assert_eq!(items[0].nodes().unwrap(), vec![[0.0, 30.0], [0.0, -10.0], [40.0, -10.0], [40.0, 30.0], [60.0, 50.0]]);
        // the right upright moves right by 5: the bottom gets longer, the slanted tail shorter, and
        // its shared node slides along the tail's own direction
        assert_eq!(ed.press(&items, [40.0, 10.0], VIEW, Tool::Select, false), Started::Segment);
        ed.drag(&mut items, [45.0, 10.0], false);
        ed.release(&items);
        let n = items[0].nodes().unwrap();
        assert!((n[2][0] - 45.0).abs() < 1e-9 && (n[2][1] + 10.0).abs() < 1e-9, "the bottom grew to x = 45: {n:?}");
        assert!((n[3][0] - 45.0).abs() < 1e-9 && (n[3][1] - 35.0).abs() < 1e-9, "the top end slid up the 45° tail: {n:?}");
        assert_eq!(n[4], [60.0, 50.0], "the tail's far node stays");
        for (b, a) in before.iter().zip(angles(&items[0])) {
            assert!((b - a).abs() < 1e-9, "every segment kept its angle: {before:?} → {:?}", angles(&items[0]));
        }
        // shrinking a neighbour through zero length would turn it round: that shift is refused
        let same = items[0].clone();
        assert_eq!(ed.press(&items, [45.0, 10.0], VIEW, Tool::Select, false), Started::Segment);
        ed.drag(&mut items, [80.0, 10.0], false);
        ed.release(&items);
        assert_eq!(items[0], same, "no segment may flip, so the shape stays at its last good place");
    }

    #[test]
    fn a_press_on_the_selection_moves_it_all_a_press_beside_it_picks_one_segment() {
        use crate::Outcome;
        // a Z: (0,0) → (40,0) → (0,30) → (40,30)
        let mut items = vec![Item::new(Guid::from(1), Path::new(vec![[0.0, 0.0], [40.0, 0.0], [0.0, 30.0], [40.0, 30.0]], false))];
        let mut ed = Editor::default();
        // a selection box round it selects the whole polyline, nothing of it picked
        assert_eq!(ed.press(&items, [-5.0, -5.0], VIEW, Tool::Select, false), Started::Band);
        ed.drag(&mut items, [45.0, 35.0], false);
        assert_eq!(ed.release(&items), Outcome::Selected);
        assert_eq!(ed.selection, vec![Guid::from(1)]);
        assert!(ed.polyline_whole(&items), "the whole polyline is selected");

        // a drag on any of its segments now moves the whole selection
        assert_eq!(ed.press(&items, [20.0, 30.0], VIEW, Tool::Select, false), Started::Move);
        ed.drag(&mut items, [25.0, 33.0], false);
        assert_eq!(ed.release(&items), Outcome::Moved);
        assert_eq!(items[0].nodes().unwrap(), vec![[5.0, 3.0], [45.0, 3.0], [5.0, 33.0], [45.0, 33.0]], "everything moved together");
        assert!(ed.polyline_whole(&items), "still all selected after the move");

        // a click on the whole selection (no drag) turns it to rotating, as on any shape; a further
        // click on a segment narrows it to that segment
        assert_eq!(ed.press(&items, [25.0, 33.0], VIEW, Tool::Select, false), Started::Move);
        assert_eq!(ed.release(&items), Outcome::Selected);
        assert!(ed.rotate_mode, "the second click rotates");
        assert_eq!(ed.press(&items, [25.0, 33.0], VIEW, Tool::Select, false), Started::Move);
        assert_eq!(ed.release(&items), Outcome::Selected);
        assert_eq!(ed.active_segment, Some((Guid::from(1), 2)), "just the top segment is picked now");

        // with one segment picked, a drag on another segment picks that one and moves it alone
        assert_eq!(ed.press(&items, [25.0, 3.0], VIEW, Tool::Select, false), Started::Segment);
        assert_eq!(ed.active_segment, Some((Guid::from(1), 0)), "the bottom segment is the selection now");
        ed.drag(&mut items, [25.0, -1.0], false);
        assert_eq!(ed.release(&items), Outcome::NodeMoved);
        let n = items[0].nodes().unwrap();
        assert_eq!(n[0], [5.0, -1.0], "the bottom's free start went down");
        assert_eq!(n[3], [45.0, 33.0], "the top segment stayed");
        assert!((n[1][1] + 1.0).abs() < 1e-9, "the bottom moved alone, parallel");
    }

    #[test]
    fn a_dragged_segment_snaps_its_line_onto_a_node() {
        use crate::snap::{SnapPolicies, Snapping};
        // the bottom segment of an L is pulled up to 9.6; a lone node of another shape sits at y = 10
        let mut items = vec![Item::new(Guid::from(1), Path::new(vec![[0.0, 0.0], [40.0, 0.0], [40.0, 30.0]], false)), Item::new(Guid::from(2), Path::new(vec![[80.0, 10.0], [90.0, 20.0]], false))];
        let mut ed = Editor::default();
        ed.snapping = Snapping { policies: SnapPolicies::default(), grid: None, radius: 1.0 };
        assert_eq!(ed.press(&items, [20.0, 0.0], VIEW, Tool::Select, false), Started::Segment);
        ed.drag(&mut items, [20.0, 9.6], false);
        assert_eq!(items[0].nodes().unwrap()[0], [0.0, 10.0], "the moved line runs through the node at y = 10");
        assert!(ed.last_snap.is_some(), "the catch is marked");
    }
}
