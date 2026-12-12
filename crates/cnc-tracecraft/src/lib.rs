//! A traced outline made clean. A scanned outline is a closed ring of many points that wobble a
//! little round the true edge; here it becomes what the object is made of: straight lines and
//! circular arcs, each within a tolerance of the ring.
//!
//! How (stage 1, without constraints between the pieces):
//! 1. The ring is resampled evenly, and its corners found from how sharply it turns within a short
//!    window ([`corners`]): a corner turns much in little length, a large radius only a little.
//! 2. Each stretch between corners is fitted with a line and with a circle ([`fit`]); when neither
//!    keeps within the tolerance it is split where it is off most, again and again (split).
//! 3. Neighbours that together still fit one line or arc are joined again (merge).
//! 4. The pieces meet where their lines cross, or else half way between them, and become a closed
//!    bulge polyline ([`Contour`]).
//!
//! Plain geometry on `[f64; 2]` in millimetres, no UI and no other crate but the plain geometry of
//! `cnc-geom`, so it can be used (and tested) apart from the scan.

mod fit;

use cnc_geom::{dist, dist_to_ring, signed_area};

// WHY the circle fit public: the scan tells a ring that is a circle once it is changed by hand
pub use fit::{circle as fit_circle, Circle, Line};

/// A point, mm.
pub type P = [f64; 2];

/// How the ring is made clean.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// How far the lines and arcs may be off the ring, mm.
    pub tolerance: f64,
    /// How sharply the ring must turn within [`CORNER_WINDOW`] to be a corner, degrees.
    pub corner: f64,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { tolerance: 0.3, corner: 35.0 }
    }
}

/// The length of ring over which its turning is taken to find corners, mm. // WHY 1.5: a rounded
/// corner of a phone (8 mm) turns about 20° in it, a corner the trace smoothed (½ mm) nearly 90°.
pub const CORNER_WINDOW: f64 = 1.5;

/// How much of the ring next to a corner is left out of fitting the pieces on either side, mm.
// WHY: the trace rounds every corner a little (its smoothing); those points belong to neither
// side, and would pull both lines off or split a tiny arc off each corner.
const CORNER_GUARD: f64 = 1.0;

/// Radii above this are taken as straight, mm.
const LARGEST_RADIUS: f64 = 10_000.0;

/// One corner of a [`Contour`]: where it is, and how the piece from it to the next vertex bends.
/// `bulge` is tan(¼ of the arc's angle), 0 for a straight line; positive when the arc turns from
/// the x axis towards the y axis (the convention of `cavalier_contours`, on these coordinates).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vertex {
    pub p: P,
    pub bulge: f64,
}

/// A closed ring of lines and arcs: from each vertex to the next, the last back to the first.
#[derive(Clone, Debug, PartialEq)]
pub struct Contour {
    pub vertices: Vec<Vertex>,
}

impl Contour {
    /// How many of its pieces are straight, and how many are arcs.
    pub fn counts(&self) -> (usize, usize) {
        let arcs = self.vertices.iter().filter(|v| v.bulge != 0.0).count();
        (self.vertices.len() - arcs, arcs)
    }

    /// The ring as points again: the vertices, and along each arc as many more as keep the
    /// straight lines between them within `chord_error` mm of the arc.
    pub fn points(&self, chord_error: f64) -> Vec<P> {
        let n = self.vertices.len();
        let mut out = Vec::new();
        for i in 0..n {
            let (v, next) = (self.vertices[i], self.vertices[(i + 1) % n].p);
            out.push(v.p);
            if let Some(arc) = Arc::of(v.p, next, v.bulge) {
                // the angle a chord of the given error spans on this radius
                let step = 2.0 * (1.0 - (chord_error / arc.radius).min(1.0)).acos();
                let parts = ((arc.sweep.abs() / step.max(1e-3)).ceil() as usize).max(2);
                out.extend((1..parts).map(|j| arc.at(arc.start + arc.sweep * j as f64 / parts as f64)));
            }
        }
        out
    }

    /// How far the farthest point of `ring` is from it, mm.
    pub fn deviation(&self, ring: &[P]) -> f64 {
        let fine = self.points(0.002);
        resampled(ring, 0.25).iter().map(|p| dist_to_ring(*p, &fine)).fold(0.0, f64::max)
    }
}

/// An arc from its centre: radius, the angle it starts at and how far it turns (radians, signed).
struct Arc {
    centre: P,
    radius: f64,
    start: f64,
    sweep: f64,
}

impl Arc {
    /// The arc from `a` to `b` of `bulge`; None for a straight piece.
    fn of(a: P, b: P, bulge: f64) -> Option<Arc> {
        if bulge == 0.0 {
            return None;
        }
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let chord = dx.hypot(dy);
        if chord == 0.0 {
            return None;
        }
        let sweep = 4.0 * bulge.atan();
        // from the chord's middle to the centre, along its left normal: half the chord times cot(sweep / 2)
        let along = chord / 2.0 * (1.0 - bulge * bulge) / (2.0 * bulge);
        let centre = [(a[0] + b[0]) / 2.0 - dy / chord * along, (a[1] + b[1]) / 2.0 + dx / chord * along];
        let radius = (a[0] - centre[0]).hypot(a[1] - centre[1]);
        Some(Arc { centre, radius, start: (a[1] - centre[1]).atan2(a[0] - centre[0]), sweep })
    }

    fn at(&self, angle: f64) -> P {
        [self.centre[0] + self.radius * angle.cos(), self.centre[1] + self.radius * angle.sin()]
    }
}

/// What a stretch of the ring was fitted with.
#[derive(Clone, Copy, Debug)]
enum Shape {
    Line(Line),
    Arc(Circle),
}

impl Shape {
    /// The point on it nearest `p`.
    fn project(&self, p: P) -> P {
        match self {
            Shape::Line(l) => l.project(p),
            Shape::Arc(c) => c.project(p),
        }
    }
}

/// A stretch of the resampled ring, `from` to `to` (indices that may run past the end, round the
/// ring), with whether each end is a corner, and what it is fitted with.
#[derive(Clone, Copy, Debug)]
struct Span {
    from: usize,
    to: usize,
    corner_from: bool,
    corner_to: bool,
    shape: Shape,
    /// Made straight when a joint in it was taken out: it runs from and to these, the joints that
    /// were its ends then.
    straight: Option<(P, P)>,
}

/// `ring` (closed, the first point not repeated) as lines and arcs within `settings.tolerance`.
/// None when it is too small to say anything of (fewer than a handful of points' worth).
pub fn simplify(ring: &[P], settings: &Settings) -> Option<Contour> {
    simplify_dropping(ring, settings, &[], 0.0)
}

/// As [`simplify`], with the vertices the person took out left out: for each point of `drop`,
/// the vertex within `reach` mm of it is taken away and the two pieces it joined become one,
/// fitted anew to all their points (within the tolerance or not). One piece is never split.
pub fn simplify_dropping(ring: &[P], settings: &Settings, drop: &[P], reach: f64) -> Option<Contour> {
    let tol = settings.tolerance.max(0.01);
    // WHY a step of a third of the tolerance (at most ¼ mm): fine enough that the fits see the
    // shape of the ring between its own points, which the trace keeps spare.
    let step = (tol / 3.0).min(0.25);
    let pts = resampled(ring, step);
    let n = pts.len();
    if n < 12 {
        return None;
    }
    let ctx = Ctx { pts: &pts, tol, guard: (CORNER_GUARD / step).round() as usize };
    let found = corners(&pts, step, settings.corner);

    // a ring without corners: a circle, or split in two at its farthest points to start
    let mut spans = Vec::new();
    if found.is_empty() {
        let whole: Vec<P> = pts.clone();
        if let Some(c) = fit::circle(&whole).filter(|c| c.radius < LARGEST_RADIUS && c.max_error(&whole) <= tol) {
            return Some(full_circle(c, signed_area(ring) > 0.0));
        }
        let far = (0..n).max_by(|&a, &b| dist(pts[0], pts[a]).total_cmp(&dist(pts[0], pts[b])))?;
        ctx.split(0, far, false, false, &mut spans);
        ctx.split(far, n, false, false, &mut spans);
    } else {
        for (k, &c) in found.iter().enumerate() {
            let next = found.get(k + 1).copied().unwrap_or(found[0] + n);
            ctx.split(c, next, true, true, &mut spans);
        }
    }
    ctx.merge(&mut spans);
    for d in drop {
        ctx.drop_joint(&mut spans, *d, reach);
    }
    Some(ctx.contour(&spans))
}

/// What the splitting and joining work on.
struct Ctx<'a> {
    pts: &'a [P],
    tol: f64,
    /// [`CORNER_GUARD`] in points.
    guard: usize,
}

impl Ctx<'_> {
    fn at(&self, i: usize) -> P {
        self.pts[i % self.pts.len()]
    }

    /// The points a span is fitted on: all of it, less the guard at a corner end.
    fn fitted(&self, from: usize, to: usize, corner_from: bool, corner_to: bool) -> Vec<P> {
        let (mut a, mut b) = (from, to);
        if to - from > 2 * self.guard + 4 {
            a += if corner_from { self.guard } else { 0 };
            b -= if corner_to { self.guard } else { 0 };
        }
        (a..=b).map(|i| self.at(i)).collect()
    }

    /// The best of a line and an arc for the points, and whether it keeps within the tolerance;
    /// else where the points are off most (an index into them).
    fn choose(&self, points: &[P]) -> Result<Shape, usize> {
        let line = fit::line(points);
        let arc = fit::circle(points).filter(|c| c.radius < LARGEST_RADIUS);
        let line_max = line.map(|l| l.max_error(points));
        let arc_max = arc.map(|c| c.max_error(points));
        let line_ok = line_max.is_some_and(|e| e <= self.tol);
        let arc_ok = arc_max.is_some_and(|e| e <= self.tol);
        match (line, arc) {
            (Some(l), Some(c)) if line_ok && arc_ok => {
                // WHY the residuals compared: a flat arc fits a line within the tolerance too, but
                // the line is then off in one long bow (it misses systematically), the arc only by
                // the ring's own wobble. Clearly better, and bowed beyond the wobble: an arc.
                let (lr, cr) = (l.rms_error(points), c.rms_error(points));
                Ok(if cr * 2.0 < lr && line_max.unwrap_or(0.0) > self.tol / 3.0 { Shape::Arc(c) } else { Shape::Line(l) })
            }
            (Some(l), _) if line_ok => Ok(Shape::Line(l)),
            (_, Some(c)) if arc_ok => Ok(Shape::Arc(c)),
            _ => {
                let worst = |e: &dyn Fn(P) -> f64| (0..points.len()).max_by(|&a, &b| e(points[a]).total_cmp(&e(points[b]))).unwrap_or(0);
                // where the better of the two misses most
                Err(match (line, arc) {
                    (Some(_), Some(c)) if arc_max < line_max => worst(&|p| c.error(p)),
                    (Some(l), _) => worst(&|p| l.error(p)),
                    (None, Some(c)) => worst(&|p| c.error(p)),
                    (None, None) => points.len() / 2,
                })
            }
        }
    }

    /// The span `from`..=`to` as pieces within the tolerance, split where it is off most until
    /// each piece keeps within it (or is too short to split), appended to `out` in order.
    fn split(&self, from: usize, to: usize, corner_from: bool, corner_to: bool, out: &mut Vec<Span>) {
        let points = self.fitted(from, to, corner_from, corner_to);
        let offset = if to - from > 2 * self.guard + 4 && corner_from { self.guard } else { 0 };
        let shape = match self.choose(&points) {
            Ok(shape) => shape,
            Err(worst) => {
                // WHY at least 3 points on either side: a line or a circle needs that many
                let inside = |at: usize| at >= from + 3 && at + 3 <= to;
                // WHY not always where the fit is off most: a circle laid over a corner misses
                // most at its two ends, where no split helps; then where the ring is farthest
                // from its chord (Douglas–Peucker), and failing that its middle
                let (a, b) = (self.at(from), self.at(to));
                let chord = Line::through(a, b);
                let far = (from..=to).max_by(|&i, &j| chord.error(self.at(i)).total_cmp(&chord.error(self.at(j)))).unwrap_or(from);
                let at = [from + offset + worst, far, (from + to) / 2].into_iter().find(|&i| inside(i)).unwrap_or(from);
                if inside(at) {
                    self.split(from, at, corner_from, false, out);
                    self.split(at, to, false, corner_to, out);
                    return;
                }
                // too short to split: the better of the two, even off the tolerance
                self.closest(&points, from, to)
            }
        };
        out.push(Span { from, to, corner_from, corner_to, shape, straight: None });
    }

    /// Neighbours that are no corner apart and together still fit one line or arc, joined; again
    /// until none are left to join.
    fn merge(&self, spans: &mut Vec<Span>) {
        loop {
            let mut joined = false;
            let mut i = 0;
            while spans.len() > 1 && i < spans.len() {
                let j = (i + 1) % spans.len();
                let (a, b) = (spans[i], spans[j]);
                // round the ring, the last span's indices run past the end; the first's then lie a ring further
                let to = if j == 0 { b.to + self.pts.len() } else { b.to };
                if !a.corner_to && spans.len() > 1 {
                    if let Ok(shape) = self.choose(&self.fitted(a.from, to, a.corner_from, b.corner_to)) {
                        spans[i] = Span { from: a.from, to, corner_from: a.corner_from, corner_to: b.corner_to, shape, straight: None };
                        spans.remove(j);
                        if j == 0 {
                            // WHY it stays last, its end past the ring's: moved first, its start
                            // would lie after the next span's end, and every span needs from <= to.
                            // The ring now starts where the next first span does.
                            i -= 1;
                        }
                        joined = true;
                        continue;
                    }
                }
                i += 1;
            }
            if !joined {
                return;
            }
        }
    }

    /// The joint (as [`Ctx::contour`] puts it) within `reach` of `d` taken out: the two spans it
    /// joins become one straight line between the joints at their other ends, which stay where
    /// they are. // WHY not below 3 spans: two, joined, would be one piece meeting itself.
    // WHY straight, not fitted anew: the person takes a point out to have its neighbours joined
    // directly; a fit of the trace between them can be an arc far off it, even a loop
    fn drop_joint(&self, spans: &mut Vec<Span>, d: P, reach: f64) {
        let n = spans.len();
        if n < 3 {
            return;
        }
        let Some((k, _)) = (0..n).map(|k| (k, dist(self.joint(&spans[(k + n - 1) % n], &spans[k]), d))).filter(|(_, e)| *e <= reach).min_by(|a, b| a.1.total_cmp(&b.1)) else { return };
        let i = (k + n - 1) % n;
        let (a, b) = (spans[i], spans[k]);
        // round the ring, as in `merge`: joined with the first, the last span's end runs past the ring's
        let to = if k == 0 { b.to + self.pts.len() } else { b.to };
        let (start, end) = (self.joint(&spans[(i + n - 1) % n], &a), self.joint(&b, &spans[(k + 1) % n]));
        let shape = Shape::Line(Line::through(start, end));
        spans[i] = Span { from: a.from, to, corner_from: a.corner_from, corner_to: b.corner_to, shape, straight: Some((start, end)) };
        spans.remove(k);
    }

    /// Of a line and an arc, the one nearer `points` at their worst, kept to or not.
    fn closest(&self, points: &[P], from: usize, to: usize) -> Shape {
        let line = fit::line(points).map(|l| (l.max_error(points), Shape::Line(l)));
        let arc = fit::circle(points).filter(|c| c.radius < LARGEST_RADIUS).map(|c| (c.max_error(points), Shape::Arc(c)));
        match (line, arc) {
            (Some(l), Some(c)) => if c.0 < l.0 { c.1 } else { l.1 },
            (Some(l), None) => l.1,
            (None, Some(c)) => c.1,
            (None, None) => Shape::Line(Line::through(self.at(from), self.at(to))),
        }
    }

    /// The spans as a closed bulge polyline: a vertex where each meets the next.
    fn contour(&self, spans: &[Span]) -> Contour {
        let n = spans.len();
        if n == 1 {
            if let Shape::Arc(c) = spans[0].shape {
                return full_circle(c, signed_area(self.pts) > 0.0);
            }
        }
        // where span k-1 ends and span k starts
        let joints: Vec<P> = (0..n).map(|k| self.joint(&spans[(k + n - 1) % n], &spans[k])).collect();
        let vertices = (0..n)
            .map(|k| {
                let (a, b) = (joints[k], joints[(k + 1) % n]);
                let bulge = match spans[k].shape {
                    Shape::Line(_) => 0.0,
                    Shape::Arc(c) => c.bulge(a, b, &(spans[k].from..=spans[k].to).map(|i| self.at(i)).collect::<Vec<_>>()),
                };
                Vertex { p: a, bulge }
            })
            .collect();
        Contour { vertices }
    }

    /// Where span `a` ends and `b` begins: where a span made straight ([`Span::straight`]) has its
    /// end; at a corner between two lines, where the lines cross (the corner as it was before the
    /// trace rounded it); else half way between the two shapes.
    fn joint(&self, a: &Span, b: &Span) -> P {
        // a span made straight keeps its ends where they were, so its neighbours don't move
        if let Some((start, _)) = b.straight {
            return start;
        }
        if let Some((_, end)) = a.straight {
            return end;
        }
        let p = self.at(b.from);
        if let (Shape::Line(la), Shape::Line(lb), true) = (a.shape, b.shape, a.corner_to) {
            if let Some(x) = la.crossing(&lb) {
                // WHY only near: lines that are almost parallel cross far off
                if dist(x, p) <= 3.0 * CORNER_GUARD + self.tol {
                    return x;
                }
            }
        }
        let (u, v) = (a.shape.project(p), b.shape.project(p));
        [(u[0] + v[0]) / 2.0, (u[1] + v[1]) / 2.0]
    }
}

/// A whole circle: two half arcs, turning the way the ring did (`positive`: from x towards y).
fn full_circle(c: Circle, positive: bool) -> Contour {
    let b = if positive { 1.0 } else { -1.0 };
    Contour {
        vertices: vec![
            Vertex { p: [c.centre[0] + c.radius, c.centre[1]], bulge: b },
            Vertex { p: [c.centre[0] - c.radius, c.centre[1]], bulge: b },
        ],
    }
}

/// Where the ring `pts` (evenly `step` apart) has a corner: it turns by more than `degrees`
/// within [`CORNER_WINDOW`], and most there. Sorted.
fn corners(pts: &[P], step: f64, degrees: f64) -> Vec<usize> {
    let n = pts.len();
    let k = ((CORNER_WINDOW / 2.0 / step).round() as usize).max(1);
    if n < 4 * k {
        return Vec::new();
    }
    let turning: Vec<f64> = (0..n)
        .map(|i| {
            let (a, p, b) = (pts[(i + n - k) % n], pts[i], pts[(i + k) % n]);
            let (u, v) = ([p[0] - a[0], p[1] - a[1]], [b[0] - p[0], b[1] - p[1]]);
            (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1]).abs().to_degrees()
        })
        .collect();
    (0..n)
        .filter(|&i| turning[i] > degrees)
        // the sharpest within the window; of equals, the first
        .filter(|&i| (1..=k).all(|d| turning[i] >= turning[(i + d) % n] && turning[i] > turning[(i + n - d) % n]))
        .collect()
}

/// `ring` with points evenly `step` apart, starting at its first point.
fn resampled(ring: &[P], step: f64) -> Vec<P> {
    cnc_geom::resampled(ring, true, step)
}

#[cfg(test)]
mod tests;
