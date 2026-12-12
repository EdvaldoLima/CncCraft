//! 2D shapes for a design program, independent of any UI toolkit:
//!
//! - [`forms`]: one class per kind of shape ([`Rect`], [`Circle`], [`Ellipse`], [`Polygon`],
//!   [`Path`], [`Compound`], [`Text`]) and the [`Shape`] that holds any of them;
//! - [`region`] and [`ops`]: union, difference, intersection, expand / shrink and mirroring;
//! - [`snap`]: snapping to nodes, centres, midpoints, job points, a grid and angle steps;
//! - [`Editor`]: select, move, resize and node-edit gestures, fed with pointer events in world
//!   coordinates (Y up) and working on anything that implements [`Editable`] (such as [`Item`]).
//!
//! The editor rewrites shapes from snapshots taken when a gesture starts, so a gesture never
//! accumulates rounding error and can always be cancelled.
//!
//! ```
//! use shape_edit::{Editor, Guid, Item, Rect, Shape, Tool, View};
//! let mut items = vec![Item::new(Guid::new(), Rect::new([5.0, 5.0], 10.0, 10.0))];
//! let mut ed = Editor::default();
//! let view = View { tolerance: 1.0, handle_pad: 0.0 };
//! // shapes are picked on their line: grab the left edge and drag it 10 to the right
//! ed.press(&items, [0.0, 5.0], view, Tool::Select, false);
//! ed.drag(&mut items, [10.0, 5.0], false);
//! ed.release(&items);
//! assert_eq!(items[0].shape, Shape::Rect(Rect::new([15.0, 5.0], 10.0, 10.0)));
//! ```

mod editor;
pub mod calc;
pub mod constraint_set;
pub mod constraints;
pub mod fonts;
pub mod forms;
pub mod geometry;
mod guid;
mod handles;
mod item;
pub mod medial;
pub mod offset;
pub mod ops;
pub mod region;
pub mod single_line;
pub mod snap;
pub mod units;
pub mod values;
pub mod vars;
pub mod vector;

pub use constraint_set::ConstraintSet;
pub use constraints::{Align, Anchor, Axis, Constrains, ConstraintView, Distance, Fix, OnLine, Orient, SizeConstraint, Tangent};
pub use editor::{Editor, Gesture, Outcome, Started, Tool, View, ROTATE_STEM};
pub use forms::{Arc, Circle, Compound, Dim, DimLine, Draw, Ellipse, Flip, Form, Generated, Grip, GripKind, Outline, Path, Polygon, Rect, RefImage, Shape, Slot, SLOT_DEFAULT_RADIUS, Spline, SplineNode, Text, Vertex};
pub use geometry::Contour;
pub use guid::Guid;
pub use handles::{anchor_for, handle_at, handle_point, selection_bounds, Handle};
pub use item::{can_group, group_items, ungroup_items, Item, Source};
pub use offset::Offset;
pub use region::{Region, Ring};
pub use snap::{snap_angle, GapGuide, MoveSnap, SnapKind, SnapPolicies, Snapping};
pub use values::{Value, Values};
pub use vars::{Resolved, VarEvent, Variable, Variables};
pub use vector::{Corner, CornerKind};

/// How a selected shape shows that it is selected, chosen by the shape's own class (its
/// "selection feedback").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionStyle {
    /// A box round the shape with eight handles, the outline in marching dashes (rectangles,
    /// vectors, several shapes together).
    Box,
    /// The box with handles at its four corners only: a shape that keeps its proportions when it
    /// is resized (a text), so there is no side to pull on its own.
    Corners,
    /// A ring-like shape: a solid outline, its centre, and four handles on the sides (circles and
    /// ellipses); no box.
    Ring,
    /// An open vector (a straight line is its two-node case), edited as in Fusion 360: a solid line
    /// with a handle on every node, no box. A node drags freely, a segment drags parallel to itself
    /// (both its nodes move across it, never along it), the centre mark moves the whole.
    Polyline,
    /// A shape whose outline is produced by a relation to another shape (a text poured into an
    /// outline — "Envelope"): a box in marching dashes with its centre move handle, but no resize
    /// handles and no node editing. It can be selected and moved; its shape is changed only by
    /// changing what drives it, or by letting the relation go. Editing it directly would turn it
    /// into plain curves and lose what it is.
    Driven,
}

impl SelectionStyle {
    /// Whether the selection shows as a box (with all its handles, or the corners only).
    pub fn boxed(self) -> bool {
        matches!(self, SelectionStyle::Box | SelectionStyle::Corners)
    }
}

/// A point in world coordinates (millimetres, X right, Y up).
pub type Pt = [f64; 2];

/// What the editor needs to know about a shape. Transform methods return a new shape so the
/// editor can always rebuild from the snapshot taken when a gesture began.
pub trait Editable: Clone {
    fn id(&self) -> Guid;
    /// Axis-aligned bounds in world coordinates.
    fn bounds(&self) -> Option<(Pt, Pt)>;
    /// The point the selection's centre mark (the move handle) sits on when this shape is the one
    /// selected shape. Defaults to the middle of the bounds; an arc overrides it to the circle's
    /// centre, which can lie outside the bounds.
    fn centre_point(&self) -> Option<Pt> {
        self.bounds().map(|(lo, hi)| [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0])
    }
    /// The angle the shape keeps of its own, if it has one (see `Shape::own_rotation`).
    fn rotation(&self) -> Option<f64> {
        None
    }
    /// Whether a point within `tol` (world units) picks this shape.
    fn hit(&self, p: Pt, tol: f64) -> bool;
    /// Whether `p` lies inside the shape's area (not used for picking).
    fn contains(&self, _p: Pt) -> bool {
        false
    }
    /// The shape's layer is switched off: it is neither picked nor snapped to nor selected.
    fn hidden(&self) -> bool {
        false
    }
    /// The shape's layer is locked: it is drawn, but nothing can be done with it.
    fn frozen(&self) -> bool {
        false
    }
    /// The layer the shape is on (0 means no layer).
    fn layer(&self) -> u32 {
        0
    }
    /// The outermost group the shape is in: picking one member of a group picks all of them.
    fn group(&self) -> Option<Guid> {
        None
    }
    fn translated(&self, dx: f64, dy: f64) -> Self;
    /// Scale by (sx, sy) about the fixed world point `anchor`. Factors are always positive.
    fn scaled(&self, anchor: Pt, sx: f64, sy: f64) -> Self;
    /// Turn by `deg` degrees (anticlockwise) about `about`.
    fn rotated(&self, _about: Pt, _deg: f64) -> Self {
        self.clone()
    }

    /// The directions of the selection box this shape does not let the resize handles change:
    /// (horizontal, vertical). A size tied to a formula is a constraint, so it can't be dragged.
    fn locked_axes(&self) -> (bool, bool) {
        (false, false)
    }

    /// The shape's own extra handles while it is selected alone (its "selected decoration").
    fn grips(&self) -> Vec<Grip> {
        vec![]
    }

    /// The shape with grip `kind` dragged to `p`.
    fn with_grip(&self, _kind: GripKind, _p: Pt) -> Self {
        self.clone()
    }

    /// Points other shapes and the pointer can snap to (nodes, centre, midpoints).
    fn snap_points(&self) -> Vec<(Pt, SnapKind)> {
        vec![]
    }

    /// Whether this shape can only be resized evenly (a circle stays a circle: even a side handle
    /// grows it in both directions).
    fn keeps_proportions(&self) -> bool {
        false
    }

    /// How this shape looks when it is the one selected shape.
    fn selection_style(&self) -> SelectionStyle {
        SelectionStyle::Box
    }

    /// Whether node `index` of [`Self::nodes`] is a point on the outline, not a curve handle: only
    /// those get a handle when the shape is selected as an open vector.
    fn is_point_node(&self, _index: usize) -> bool {
        true
    }

    /// The editable nodes in world coordinates, or `None` when the shape has no nodes.
    fn nodes(&self) -> Option<Vec<Pt>> {
        None
    }
    /// Whether the node list closes back on itself (used by the default [`Self::segments`]).
    fn nodes_closed(&self) -> bool {
        false
    }
    /// The outline segments as pairs of node indices; a new node can be inserted on any of them.
    fn segments(&self) -> Vec<(usize, usize)> {
        let n = self.nodes().map_or(0, |n| n.len());
        let m = if self.nodes_closed() { n } else { n.saturating_sub(1) };
        (0..m).map(|i| (i, (i + 1) % n)).collect()
    }
    /// Distance from `p` to segment `(a, b)`.  Default: straight-line distance.  Splines
    /// override this to walk the Bezier tessellation.
    fn segment_distance(&self, p: Pt, seg_a: usize, seg_b: usize) -> f64 {
        let Some(nodes) = self.nodes() else { return f64::MAX };
        if seg_a >= nodes.len() || seg_b >= nodes.len() { return f64::MAX; }
        geometry::dist_to_segment(p, nodes[seg_a], nodes[seg_b])
    }
    /// The shape with node `index` moved to world point `p`.
    fn with_node(&self, _index: usize, _p: Pt) -> Self {
        self.clone()
    }
    /// The shape with a new node at world point `p`, inserted after node `after`.
    fn with_inserted_node(&self, _after: usize, _p: Pt) -> Self {
        self.clone()
    }
    /// The shape without node `index`, or `None` when it would become degenerate.
    fn without_node(&self, _index: usize) -> Option<Self> {
        None
    }
}
