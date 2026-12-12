//! The outline on the still as the person makes it: for the outer edge and each hole one closed
//! Bezier path, or a circle where the edge is round, and nothing beside it. What is shown is what
//! goes into the drawing: a path's nodes are the points, its handles the "tension" of a point. Every change works on it as it is now: a
//! point dragged, its handles dragged, made a corner or a Bezier point, taken out, a hole taken
//! out, and the sliders too (simplifying, smoothing, the least area). No copy of the outline as
//! traced is kept, so nothing changed comes back by itself (only by undoing).

use cnc_tracecraft::Contour;
use cnc_vision::outline::{self, Outline};
use cnc_vision::Mm;
use shape_edit::SplineNode;
use std::f64::consts::FRAC_PI_2;

/// How finely the curves are given as points (mm a chord may be off its curve): far below what a
/// cutter makes of it.
pub(super) const CHORD_ERROR: f64 = 0.01;

/// How far along to its neighbour a handle reaches when a corner is made a Bezier point: as the
/// drawing's splines make their handles ([`shape_edit::Spline::from_points`]).
const TENSION: f64 = 0.3;

/// One closed edge of the outline (sheet mm).
#[derive(Clone, Debug, PartialEq)]
pub enum Ring {
    Circle { centre: Mm, radius: f64 },
    /// A Bezier path: from each node to the next, the last back to the first.
    Path(Vec<SplineNode>),
}

impl Ring {
    /// Its nodes; a circle has none.
    pub fn nodes(&self) -> &[SplineNode] {
        match self {
            Ring::Circle { .. } => &[],
            Ring::Path(nodes) => nodes,
        }
    }

    /// The ring as points (the first not repeated at the end), none more than `chord_error` mm
    /// off it between them: a path's nodes, and along its curved pieces as many more as needed.
    pub fn points(&self, chord_error: f64) -> Vec<Mm> {
        match self {
            Ring::Circle { centre, radius } => {
                let step = 2.0 * (1.0 - (chord_error / radius).min(1.0)).acos();
                let n = ((std::f64::consts::TAU / step.max(1e-3)).ceil() as usize).max(8);
                (0..n).map(|k| k as f64 / n as f64 * std::f64::consts::TAU).map(|a| [centre[0] + radius * a.cos(), centre[1] + radius * a.sin()]).collect()
            }
            Ring::Path(nodes) => path_points(nodes, chord_error),
        }
    }

    /// Through `f` (sheet mm to the drawing's, which keeps lengths).
    pub fn mapped(&self, f: impl Fn(Mm) -> Mm) -> Ring {
        match self {
            Ring::Circle { centre, radius } => Ring::Circle { centre: f(*centre), radius: *radius },
            Ring::Path(nodes) => Ring::Path(nodes.iter().map(|n| SplineNode { pos: f(n.pos), cp_in: f(n.cp_in), cp_out: f(n.cp_out), smooth: n.smooth }).collect()),
        }
    }
}

/// The outline on the still (sheet mm, the picture as it was taken, unturned).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Shape {
    pub outer: Ring,
    pub holes: Vec<Hole>,
}

/// A hole of a [`Shape`].
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Hole {
    pub ring: Ring,
    /// Taken out: no part of the outline taken, but still there to be taken back in.
    pub out: bool,
}

/// A node of a [`Shape`]: its ring (0 the outer, then the holes) and its place in the ring.
pub(super) type At = (usize, usize);

/// One of the two handles of a node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Handle {
    /// The one the curve arrives along.
    In,
    /// The one it leaves along.
    Out,
}

impl Shape {
    /// `o`, as traced, made of lines and arcs within `settings`, as Bezier paths.
    pub fn of(o: &Outline, settings: &cnc_tracecraft::Settings) -> Shape {
        Shape { outer: shaped(&o.outer, settings), holes: o.holes.iter().map(|h| Hole { ring: shaped(h, settings), out: false }).collect() }
    }

    /// Made of lines and arcs anew within `settings`, from what it is now.
    pub fn simplified(&self, settings: &cnc_tracecraft::Settings) -> Shape {
        self.each(|r| Some(shaped(&r.points(CHORD_ERROR), settings)))
    }

    /// Smoothed over `amount` mm as a trace is ([`outline::smoothed`], `per_mm` its pixels to a
    /// mm), then made of lines and arcs within `settings`.
    pub fn smoothed(&self, amount: f64, per_mm: f64, settings: &cnc_tracecraft::Settings) -> Shape {
        self.each(|r| {
            let ring = outline::smoothed(&r.points(CHORD_ERROR), amount, per_mm);
            (ring.len() >= 3).then(|| shaped(&ring, settings))
        })
    }

    /// Without the holes smaller than `area` mm².
    // WHY the holes only: the outer ring is the object itself; the least area is there to drop
    // crumbs and the rest of a shadow, and a hole is where those are
    pub fn without_holes_below(&self, area: f64) -> Shape {
        let big = |h: &&Hole| outline::signed_area(&h.ring.points(CHORD_ERROR)).abs() >= area;
        Shape { outer: self.outer.clone(), holes: self.holes.iter().filter(big).cloned().collect() }
    }

    /// Each ring as `f` makes it; one it makes nothing of stays as it is.
    fn each(&self, f: impl Fn(&Ring) -> Option<Ring>) -> Shape {
        let keep = |r: &Ring| f(r).unwrap_or_else(|| r.clone());
        Shape { outer: keep(&self.outer), holes: self.holes.iter().map(|h| Hole { ring: keep(&h.ring), out: h.out }).collect() }
    }

    /// The ring `r` (0 the outer, then the holes), if there is one.
    pub fn ring(&self, r: usize) -> Option<&Ring> {
        if r == 0 {
            Some(&self.outer)
        } else {
            self.holes.get(r - 1).map(|h| &h.ring)
        }
    }

    fn ring_mut(&mut self, r: usize) -> &mut Ring {
        if r == 0 {
            &mut self.outer
        } else {
            &mut self.holes[r - 1].ring
        }
    }

    /// The outer ring and the holes not taken out, with their numbers.
    pub fn kept(&self) -> impl Iterator<Item = (usize, &Ring)> {
        std::iter::once((0, &self.outer)).chain(self.holes.iter().enumerate().filter(|(_, h)| !h.out).map(|(i, h)| (i + 1, &h.ring)))
    }

    /// The node `at`, if there is one.
    pub fn node(&self, at: At) -> Option<&SplineNode> {
        self.ring(at.0)?.nodes().get(at.1)
    }

    /// The nodes of the path `r` (0 the outer, then the holes); none of a circle.
    fn nodes_mut(&mut self, r: usize) -> &mut Vec<SplineNode> {
        match self.ring_mut(r) {
            Ring::Path(nodes) => nodes,
            Ring::Circle { .. } => panic!("a circle has no nodes"),
        }
    }

    /// The node at `p` (but for the rounding of turning it there and back), of the outer ring or
    /// a hole not taken out.
    pub fn node_at(&self, p: Mm) -> Option<At> {
        self.kept().flat_map(|(r, ring)| ring.nodes().iter().enumerate().map(move |(i, n)| (r, i, n.pos))).find(|(_, _, q)| near(*q, p)).map(|(r, i, _)| (r, i))
    }

    /// The node `at` put at `p`, its handles with it.
    pub fn set(&mut self, at: At, p: Mm) {
        let n = &mut self.nodes_mut(at.0)[at.1];
        let d = [p[0] - n.pos[0], p[1] - n.pos[1]];
        for q in [&mut n.pos, &mut n.cp_in, &mut n.cp_out] {
            *q = [q[0] + d[0], q[1] + d[1]];
        }
    }

    /// The handle `handle` of the node `at` put at `p`. At a smooth node the other one turns with
    /// it, so that the two stay opposite (each keeps its length).
    pub fn set_handle(&mut self, at: At, handle: Handle, p: Mm) {
        let n = &mut self.nodes_mut(at.0)[at.1];
        let (this, other) = match handle {
            Handle::In => (&mut n.cp_in, &mut n.cp_out),
            Handle::Out => (&mut n.cp_out, &mut n.cp_in),
        };
        *this = p;
        let (d, len) = ([p[0] - n.pos[0], p[1] - n.pos[1]], (other[0] - n.pos[0]).hypot(other[1] - n.pos[1]));
        let k = d[0].hypot(d[1]);
        if n.smooth && k > 1e-9 && len > 1e-9 {
            *other = [n.pos[0] - d[0] / k * len, n.pos[1] - d[1] / k * len];
        }
    }

    /// The node `at` taken out: its two neighbours stay where they are, joined by a straight
    /// line. A ring of three is left as it is (it would be no ring any more).
    pub fn take_out(&mut self, at: At) {
        let ring = self.nodes_mut(at.0);
        let n = ring.len();
        if n > 3 {
            let (before, after) = ((at.1 + n - 1) % n, (at.1 + 1) % n);
            for (k, out) in [(before, true), (after, false)] {
                let node = &mut ring[k];
                if out {
                    node.cp_out = node.pos;
                } else {
                    node.cp_in = node.pos;
                }
                node.smooth = false;
            }
            ring.remove(at.1);
        }
    }

    /// The node `at` a corner when it is a Bezier point, a Bezier point when it is a corner.
    pub fn toggle(&mut self, at: At) {
        let ring = self.nodes_mut(at.0);
        let n = ring.len();
        let (before, after) = (ring[(at.1 + n - 1) % n].pos, ring[(at.1 + 1) % n].pos);
        let node = &mut ring[at.1];
        if is_corner(node) {
            // WHY as the plugins' tension: the handles lie along the line from the point before to
            // the one after, each a part of the way to its neighbour, so the curve passes smoothly
            let d = [after[0] - before[0], after[1] - before[1]];
            let len = d[0].hypot(d[1]).max(1e-12);
            let (u, p) = ([d[0] / len, d[1] / len], node.pos);
            let (back, on) = (dist(before, p) * TENSION, dist(p, after) * TENSION);
            *node = SplineNode::smooth(p, [p[0] - u[0] * back, p[1] - u[1] * back], [p[0] + u[0] * on, p[1] + u[1] * on]);
        } else {
            *node = SplineNode::corner(node.pos);
        }
    }

    /// The rings as they go into the drawing, each through `f` (sheet mm to the drawing's): the
    /// outer first, then the holes not taken out.
    pub fn taken(&self, f: impl Fn(Mm) -> Mm) -> Vec<Ring> {
        self.kept().map(|(_, ring)| ring.mapped(&f)).collect()
    }
}

/// Whether the node has no handles: both on its point.
pub(super) fn is_corner(n: &SplineNode) -> bool {
    near(n.cp_in, n.pos) && near(n.cp_out, n.pos)
}

/// The closed Bezier path as points (the first not repeated at the end): its nodes, and along each
/// curved piece as many more as keep the straight lines between them within `chord_error` mm of it.
fn path_points(ring: &[SplineNode], chord_error: f64) -> Vec<Mm> {
    let n = ring.len();
    let mut out = Vec::new();
    for i in 0..n {
        let (a, b) = (&ring[i], &ring[(i + 1) % n]);
        out.push(a.pos);
        let (p0, p1, p2, p3) = (a.pos, a.cp_out, b.cp_in, b.pos);
        if near(p1, p0) && near(p2, p3) {
            continue;
        }
        // the polyline of n pieces is within ¾·d/n² of the curve, d the larger second difference
        let second = |a: Mm, b: Mm, c: Mm| (a[0] - 2.0 * b[0] + c[0]).hypot(a[1] - 2.0 * b[1] + c[1]);
        let d = second(p0, p1, p2).max(second(p1, p2, p3));
        let parts = ((0.75 * d / chord_error).sqrt().ceil() as usize).clamp(1, 500);
        out.extend((1..parts).map(|k| cubic(p0, p1, p2, p3, k as f64 / parts as f64)));
    }
    out
}

/// The point at `t` of the cubic Bezier piece `p0` … `p3`.
fn cubic(p0: Mm, p1: Mm, p2: Mm, p3: Mm, t: f64) -> Mm {
    let u = 1.0 - t;
    let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
    [a * p0[0] + b * p1[0] + c * p2[0] + d * p3[0], a * p0[1] + b * p1[1] + c * p2[1] + d * p3[1]]
}

/// `ring` (closed, the first point not repeated) as the circle it lies on within
/// `settings.tolerance`; else made of lines and arcs within it, as a Bezier path; one too small
/// for that (a few points' worth) as straight lines between its points.
// WHY a circle where one fits: a round hole is meant to be round, and the drawing has true
// circles; the same "how far off" the person set for the lines and arcs decides
fn shaped(ring: &[Mm], settings: &cnc_tracecraft::Settings) -> Ring {
    // WHY its points a little apart first: a ring of a few points (a square's four corners) lies
    // on a circle through them; along its sides it does not
    let dense = resampled(ring, (settings.tolerance / 3.0).clamp(0.01, 0.25));
    if let Some(c) = cnc_tracecraft::fit_circle(&dense).filter(|c| ring.len() >= 3 && c.max_error(&dense) <= settings.tolerance) {
        return Ring::Circle { centre: c.centre, radius: c.radius };
    }
    Ring::Path(match cnc_tracecraft::simplify(ring, settings) {
        Some(c) => nodes_of(&c),
        None => ring.iter().map(|p| SplineNode::corner(*p)).collect(),
    })
}

/// The closed `ring` with points at most `step` mm apart along it (its own kept).
fn resampled(ring: &[Mm], step: f64) -> Vec<Mm> {
    let n = ring.len();
    let mut out = Vec::new();
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        let parts = ((dist(a, b) / step).ceil() as usize).max(1);
        out.extend((0..parts).map(|k| k as f64 / parts as f64).map(|t| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]));
    }
    out
}

/// The lines and arcs of `c` as a Bezier path: a line's handles on its ends, an arc's along it.
/// An arc of more than a quarter turn gets nodes between, a quarter turn or less apart.
// WHY: a Bezier piece is a circle's arc only nearly, within 0.03 % of its radius up to a quarter
// turn, but some 2 % for a half one, which a cutter would show
fn nodes_of(c: &Contour) -> Vec<SplineNode> {
    let n = c.vertices.len();
    let mut out: Vec<SplineNode> = Vec::new();
    // the handle the next vertex is reached along, from the arc before it
    let mut into = None;
    for i in 0..n {
        let (v, q) = (c.vertices[i], c.vertices[(i + 1) % n].p);
        let mut node = SplineNode::corner(v.p);
        if let Some(h) = into.take() {
            node.cp_in = h;
        }
        out.push(node);
        let Some((centre, radius, start, sweep)) = arc(v.p, q, v.bulge) else { continue };
        // WHY a little over a quarter still one piece: a half circle traced comes out a hair over
        // half a turn, and would else be three pieces (and points) instead of two
        let parts = ((sweep.abs() / FRAC_PI_2) - 0.02).ceil().max(1.0) as usize;
        let step = sweep / parts as f64;
        // the handle length that makes a piece of `step` nearest its arc, signed with the turn
        let h = 4.0 / 3.0 * (step / 4.0).tan() * radius;
        let at = |a: f64| [centre[0] + radius * a.cos(), centre[1] + radius * a.sin()];
        let along = |p: Mm, a: f64, k: f64| [p[0] - a.sin() * k, p[1] + a.cos() * k];
        for k in 0..parts {
            let (a0, a1) = (start + step * k as f64, start + step * (k + 1) as f64);
            let last = out.last_mut().expect("a node before");
            last.cp_out = along(last.pos, a0, h);
            let end = if k + 1 < parts { at(a1) } else { q };
            let cp_in = along(end, a1, -h);
            if k + 1 < parts {
                out.push(SplineNode { pos: end, cp_in, cp_out: end, smooth: true });
            } else {
                into = Some(cp_in);
            }
        }
    }
    if let Some(h) = into {
        out[0].cp_in = h;
    }
    for node in &mut out {
        node.smooth = smooth(node);
    }
    out
}

/// The arc from `a` to `b` of `bulge` (see [`cnc_tracecraft::Vertex`]): its centre, radius, the
/// angle it starts at and how far it turns (radians, signed); None for a straight piece.
fn arc(a: Mm, b: Mm, bulge: f64) -> Option<(Mm, f64, f64, f64)> {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let chord = dx.hypot(dy);
    if bulge == 0.0 || chord == 0.0 {
        return None;
    }
    let sweep = 4.0 * bulge.atan();
    // from the chord's middle to the centre, along its left normal: half the chord times cot(sweep / 2)
    let along = chord / 2.0 * (1.0 - bulge * bulge) / (2.0 * bulge);
    let centre = [(a[0] + b[0]) / 2.0 - dy / chord * along, (a[1] + b[1]) / 2.0 + dx / chord * along];
    Some((centre, dist(a, centre), (a[1] - centre[1]).atan2(a[0] - centre[0]), sweep))
}

/// Smooth when the two handles lie on one line through the point, on either side of it.
fn smooth(n: &SplineNode) -> bool {
    let (a, b) = ([n.cp_in[0] - n.pos[0], n.cp_in[1] - n.pos[1]], [n.cp_out[0] - n.pos[0], n.cp_out[1] - n.pos[1]]);
    let (la, lb) = (a[0].hypot(a[1]), b[0].hypot(b[1]));
    la > 1e-9 && lb > 1e-9 && (a[0] * b[1] - a[1] * b[0]).abs() <= 1e-6 * la * lb && a[0] * b[0] + a[1] * b[1] < 0.0
}

fn dist(a: Mm, b: Mm) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// Whether `a` and `b` are one point, but for rounding.
fn near(a: Mm, b: Mm) -> bool {
    dist(a, b) < 1e-6
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(at: Mm, side: f64) -> Vec<Mm> {
        // many points, as a trace has them
        let mut ring = Vec::new();
        for (a, b) in [([0.0, 0.0], [1.0, 0.0]), ([1.0, 0.0], [1.0, 1.0]), ([1.0, 1.0], [0.0, 1.0]), ([0.0, 1.0], [0.0, 0.0])] {
            for k in 0..40 {
                let t = k as f64 / 40.0;
                ring.push([at[0] + side * (a[0] + (b[0] - a[0]) * t), at[1] + side * (a[1] + (b[1] - a[1]) * t)]);
            }
        }
        ring
    }

    fn round(centre: Mm, radius: f64) -> Vec<Mm> {
        (0..400).map(|k| k as f64 / 400.0 * std::f64::consts::TAU).map(|a| [centre[0] + radius * a.cos(), centre[1] + radius * a.sin()]).collect()
    }

    #[test]
    fn a_node_taken_out_leaves_its_neighbours_joined_straight_and_simplifying_keeps_it_so() {
        let s = cnc_tracecraft::Settings::default();
        let mut shape = Shape::of(&Outline { outer: square([0.0, 0.0], 40.0), holes: vec![] }, &s);
        assert_eq!(shape.outer.nodes().len(), 4);
        assert!(shape.outer.nodes().iter().all(is_corner), "a square's corners have no handles");
        let corner = shape.outer.nodes()[0].pos;
        let rest: Vec<Mm> = shape.outer.nodes()[1..].iter().map(|n| n.pos).collect();
        shape.take_out(shape.node_at(corner).unwrap());
        assert_eq!(shape.outer.nodes().iter().map(|n| n.pos).collect::<Vec<_>>(), rest, "the others stay where they were");
        let again = shape.simplified(&cnc_tracecraft::Settings { tolerance: 0.1, ..s });
        assert_eq!(again.outer.nodes().len(), 3, "a finer simplifying does not bring it back");
        shape.take_out((0, 0));
        assert_eq!(shape.outer.nodes().len(), 3, "a ring of three stays one");
    }

    #[test]
    fn a_round_ring_is_a_circle_and_an_arc_a_bezier_path_on_its_circle() {
        let s = cnc_tracecraft::Settings::default();
        let shape = Shape::of(&Outline { outer: square([0.0, 0.0], 60.0), holes: vec![round([30.0, 30.0], 10.0).into_iter().rev().collect()] }, &s);
        assert!(matches!(shape.outer, Ring::Path(ref nodes) if nodes.len() == 4), "the square a path of its four corners, no circle");
        let Ring::Circle { centre, radius } = shape.holes[0].ring else { panic!("{:?}", shape.holes[0].ring) };
        assert!(dist(centre, [30.0, 30.0]) < 0.01 && (radius - 10.0).abs() < 0.01, "{centre:?} {radius}");
        assert_eq!(shape.taken(|p| p), vec![shape.outer.clone(), shape.holes[0].ring.clone()], "taken as shown");
        // a half circle on a bar: an arc of half a turn, in quarters, on its circle
        let mut half: Vec<Mm> = (0..=200).map(|k| k as f64 / 200.0 * std::f64::consts::PI).map(|a| [20.0 * a.cos(), -20.0 * a.sin()]).collect();
        half.extend((1..80).map(|k| [-20.0 + 40.0 * k as f64 / 80.0, 0.0]));
        let Ring::Path(nodes) = shaped(&half, &s) else { panic!("no circle") };
        let off = Ring::Path(nodes.clone()).points(CHORD_ERROR).iter().filter(|p| p[1] < -0.5).map(|p| (dist(*p, [0.0, 0.0]) - 20.0).abs()).fold(0.0, f64::max);
        assert!(nodes.len() == 3 && off < 0.02, "two corners and one node between, on the circle: {off} {nodes:?}");
    }

    #[test]
    fn a_corner_made_a_bezier_point_gets_handles_along_its_neighbours_and_back() {
        let s = cnc_tracecraft::Settings::default();
        let mut shape = Shape::of(&Outline { outer: square([0.0, 0.0], 40.0), holes: vec![] }, &s);
        let at = (0, 1);
        let (before, after) = (shape.outer.nodes()[0].pos, shape.outer.nodes()[2].pos);
        shape.toggle(at);
        let n = shape.outer.nodes()[1];
        assert!(!is_corner(&n) && n.smooth);
        let (d, h) = ([after[0] - before[0], after[1] - before[1]], [n.cp_out[0] - n.cp_in[0], n.cp_out[1] - n.cp_in[1]]);
        assert!((d[0] * h[1] - d[1] * h[0]).abs() < 1e-9, "parallel to the line between its neighbours");
        // a handle dragged: the other turns with it
        shape.set_handle(at, Handle::Out, [n.pos[0] + 5.0, n.pos[1]]);
        let m = shape.outer.nodes()[1];
        assert!(smooth(&m), "{m:?}");
        shape.toggle(at);
        assert!(is_corner(&shape.outer.nodes()[1]), "and a corner again");
    }

    #[test]
    fn the_least_area_takes_out_the_smaller_holes_only() {
        let s = cnc_tracecraft::Settings::default();
        let hole = |at, side| square(at, side).into_iter().rev().collect::<Vec<_>>();
        let o = Outline { outer: square([0.0, 0.0], 60.0), holes: vec![hole([10.0, 10.0], 3.0), hole([30.0, 30.0], 10.0)] };
        let shape = Shape::of(&o, &s).without_holes_below(20.0);
        assert_eq!(shape.holes.len(), 1);
        assert_eq!(shape.outer, Shape::of(&o, &s).outer);
    }
}
