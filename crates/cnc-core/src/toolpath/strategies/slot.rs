//! Slot (trace) tool: cut along open or closed vectors, on the line or offset to one side by
//! the tool radius. For open vectors, the caps control whether the cutter extends past the
//! endpoints (Outer) or stops so its edge meets them (Inner).

use crate::geom::{dist, Pt};
use crate::toolpath::{ring_dir, Keep, CutContext, Out, Side, ToolpathKind};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Cap {
    #[default]
    Outer,
    Inner,
}

pub struct SlotTool {
    pub side: Side,
    pub climb: bool,
    pub caps: Cap,
}

impl ToolpathKind for SlotTool {
    fn label(&self) -> String {
        t!("Nut")
    }

    fn cut(&self, out: &mut Out, cx: &CutContext) -> Option<String> {
        let depths = cx.depths();
        if depths.is_empty() {
            return None;
        }
        let mut warning = None;
        let r = cx.radius();
        let off = match self.side {
            Side::Outside => r,
            Side::Inside => -r,
            Side::On => 0.0,
        };

        let closed = cx.closed();
        if off.abs() > 1e-9 && !closed.is_empty() {
            let region = crate::geom::Region::from_contours(&closed);
            let rings = region.offset(off).rings();
            for ring in &rings {
                let keep = if self.side == Side::Inside { Keep::Around } else { Keep::Inside };
                let pts = ring_dir(ring, self.climb, keep);
                for (i, &z) in depths.iter().enumerate() {
                    out.set_top(cx.top_of(&depths, i));
                    out.cut_ring(&pts, z, None);
                }
                out.retract();
            }
        } else {
            for c in cx.contours.iter().filter(|c| c.closed) {
                let pts = c.pts.clone();
                for (i, &z) in depths.iter().enumerate() {
                    out.set_top(cx.top_of(&depths, i));
                    out.cut_ring(&pts, z, None);
                }
                out.retract();
            }
        }

        for c in cx.contours.iter().filter(|c| !c.closed && c.pts.len() >= 2) {
            let line = single_points(&c.pts);
            if line.len() < 2 {
                warning = Some(t!("Linie zu kurz für diesen Fräser"));
                continue;
            }
            let pts = if off.abs() > 1e-9 { offset_open(&line, off) } else { Some(line) };
            let Some(pts) = pts else {
                warning = Some(t!("Ecke zu spitz für diesen Fräser"));
                continue;
            };
            let pts = self.apply_caps(&pts, r);
            // nothing is left of the line between its caps: a lone point would be a plunge
            if pts.len() < 2 {
                warning = Some(t!("Linie zu kurz für diesen Fräser"));
                continue;
            }
            for (i, &z) in depths.iter().enumerate() {
                out.set_top(cx.top_of(&depths, i));
                if i % 2 == 0 {
                    out.cut_open(&pts, z);
                } else {
                    let rev: Vec<Pt> = pts.iter().rev().copied().collect();
                    out.cut_open(&rev, z);
                }
            }
            out.retract();
        }
        warning
    }
}

impl SlotTool {
    fn apply_caps(&self, pts: &[Pt], radius: f64) -> Vec<Pt> {
        if pts.len() < 2 || radius < 1e-9 {
            return pts.to_vec();
        }
        match self.caps {
            Cap::Outer => pts.to_vec(),
            Cap::Inner => trim_ends(pts, radius),
        }
    }
}

/// Trim `radius` from each end of the polyline so the tool edge, not its centre, meets the
/// original endpoint.
fn trim_ends(pts: &[Pt], radius: f64) -> Vec<Pt> {
    if pts.len() < 2 {
        return pts.to_vec();
    }
    let mut out = pts.to_vec();

    // trim front
    let mut trimmed = 0.0;
    while trimmed < radius && out.len() >= 2 {
        let seg = dist(out[0], out[1]);
        let remaining = radius - trimmed;
        if seg <= remaining + 1e-9 {
            trimmed += seg;
            out.remove(0);
        } else {
            let f = remaining / seg;
            out[0] = [
                out[0][0] + (out[1][0] - out[0][0]) * f,
                out[0][1] + (out[1][1] - out[0][1]) * f,
            ];
            break;
        }
    }

    // trim back
    let n = out.len();
    if n < 2 {
        return out;
    }
    trimmed = 0.0;
    while trimmed < radius && out.len() >= 2 {
        let last = out.len() - 1;
        let seg = dist(out[last - 1], out[last]);
        let remaining = radius - trimmed;
        if seg <= remaining + 1e-9 {
            trimmed += seg;
            out.pop();
        } else {
            let f = remaining / seg;
            let prev = out[out.len() - 2];
            let end = out.last_mut().unwrap();
            *end = [
                end[0] + (prev[0] - end[0]) * f,
                end[1] + (prev[1] - end[1]) * f,
            ];
            break;
        }
    }
    out
}

/// The points of a line with each one given twice over (or a hair apart) kept once.
fn single_points(pts: &[Pt]) -> Vec<Pt> {
    // WHY (#29): a segment of no length has no direction, so neither an offset nor a cap can be
    // worked out from it; 1e-6 as in `Region::swept`
    let mut out: Vec<Pt> = Vec::with_capacity(pts.len());
    for &p in pts {
        if out.last().is_none_or(|&q| dist(p, q) > 1e-6) {
            out.push(p);
        }
    }
    out
}

/// Offset an open polyline by `d` to the left (positive) or right (negative). Each segment is
/// shifted perpendicular to its direction; consecutive shifted segments are joined at their
/// intersection — on the outside of a sharp corner, where that lies far off, by an arc round the
/// corner instead. `None` when the inside of a corner is too narrow for the cutter: the intersection
/// then lies far behind the line's own segments.
fn offset_open(pts: &[Pt], d: f64) -> Option<Vec<Pt>> {
    if pts.len() < 2 {
        return Some(pts.to_vec());
    }
    let normals: Vec<[f64; 2]> = pts
        .windows(2)
        .map(|w| {
            let dx = w[1][0] - w[0][0];
            let dy = w[1][1] - w[0][1];
            let len = (dx * dx + dy * dy).sqrt().max(1e-12);
            [-dy / len * d, dx / len * d]
        })
        .collect();

    let shifted: Vec<([f64; 2], [f64; 2])> = pts
        .windows(2)
        .zip(&normals)
        .map(|(w, n)| {
            ([w[0][0] + n[0], w[0][1] + n[1]], [w[1][0] + n[0], w[1][1] + n[1]])
        })
        .collect();

    let mut out = Vec::with_capacity(pts.len());
    out.push(shifted[0].0);
    for i in 0..shifted.len() - 1 {
        let (_, b1) = shifted[i];
        let (a2, _) = shifted[i + 1];
        let (u, v) = (normals[i], normals[i + 1]);
        let (cross, dot) = (u[0] * v[1] - u[1] * v[0], u[0] * v[0] + u[1] * v[1]);
        let outside = cross * d <= 0.0;
        // half of r²: the corner is sharper than 60°, the intersection over twice the radius away
        if outside && dot < -0.5 * d * d {
            out.extend(arc(pts[i + 1], u, v, d));
        } else if let Some(p) = line_intersect(shifted[i].0, b1, a2, shifted[i + 1].1) {
            let back = dist(p, pts[i + 1]);
            let shorter = dist(pts[i], pts[i + 1]).min(dist(pts[i + 1], pts[i + 2]));
            if !outside && back > 2.0 * d.abs() && back > shorter + d.abs() {
                return None;
            }
            out.push(p);
        } else {
            out.push(b1);
        }
    }
    out.push(shifted.last().unwrap().1);
    Some(out)
}

/// The points of an arc round `c` from `c + u` to `c + v`, on the outside of a corner offset by `d`.
fn arc(c: Pt, u: Pt, v: Pt, d: f64) -> Vec<Pt> {
    let from = u[1].atan2(u[0]);
    let mut turn = v[1].atan2(v[0]) - from;
    // an offset to the left goes round clockwise, one to the right counter-clockwise
    if d > 0.0 && turn > 0.0 {
        turn -= std::f64::consts::TAU;
    } else if d < 0.0 && turn < 0.0 {
        turn += std::f64::consts::TAU;
    }
    let n = (turn.abs() / 5_f64.to_radians()).ceil().max(1.0) as usize;
    (0..=n)
        .map(|k| {
            let a = from + turn * k as f64 / n as f64;
            [c[0] + d.abs() * a.cos(), c[1] + d.abs() * a.sin()]
        })
        .collect()
}

fn line_intersect(a1: Pt, a2: Pt, b1: Pt, b2: Pt) -> Option<Pt> {
    let (d1x, d1y) = (a2[0] - a1[0], a2[1] - a1[1]);
    let (d2x, d2y) = (b2[0] - b1[0], b2[1] - b1[1]);
    let denom = d1x * d2y - d1y * d2x;
    if denom.abs() < 1e-12 {
        return None;
    }
    let t = ((b1[0] - a1[0]) * d2y - (b1[1] - a1[1]) * d2x) / denom;
    Some([a1[0] + d1x * t, a1[1] + d1y * t])
}

#[cfg(test)]
mod tests {
    use shape_edit::Guid;
    use super::*;
    use crate::toolpath::{default_toolpath, Job, Strategy};
    use crate::tools::ToolLibrary;

    #[test]
    fn a_sharp_corner_never_throws_the_cutter_far_outside() {
        // in to [50, 0] and almost straight back, to either side of the line
        for back in [[0.0, 2.0], [0.0, -2.0], [0.0, 0.0]] {
            for d in [3.0, -3.0] {
                // the inside of such a corner is too narrow: no path at all
                let Some(pts) = offset_open(&[[0.0, 0.0], [50.0, 0.0], back], d) else { continue };
                assert!(pts.iter().all(|p| p[0] > -3.1 && p[0] < 53.1 && p[1].abs() < 5.1), "{back:?} {d}: {pts:?}");
            }
        }
        // a right angle keeps its sharp corner
        assert_eq!(offset_open(&[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]], -3.0).map(|p| p.len()), Some(3));
        assert!(offset_open(&[[0.0, 0.0], [50.0, 0.0], [0.0, 2.0]], 3.0).is_none(), "too narrow inside");
    }

    #[test]
    fn a_point_given_twice_is_one_point_and_the_cutter_stays_off_the_line() {
        // #29: a node twice over (e.g. from a DXF) made a segment of no length; its corner was
        // left where it was, on the line itself, and the cutter cut into the part there
        let line = vec![[0.0, 0.0], [10.0, 0.0], [10.0, 0.0], [10.0, 10.0], [10.0, 10.0 + 1e-9]];
        assert_eq!(single_points(&line), vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]]);
        let job = Job::default();
        for side in [Side::Outside, Side::Inside] {
            let mut tp = default_toolpath("slot", &ToolLibrary::load(), &job, vec![Guid::from(1)]);
            tp.strategy = Strategy::Slot { side, climb: true, caps: Cap::Outer };
            tp.tool.diameter = 6.0;
            tp.compute(&job, &[shape_edit::Item::new(Guid::from(1), shape_edit::Path::new(line.clone(), false))]);
            assert!(tp.problems.is_empty(), "{side:?}: {:?}", tp.problems);
            let cut: Vec<[f64; 2]> = tp.moves.iter().filter(|m| m.to[2] < 0.0).map(|m| [m.to[0], m.to[1]]).collect();
            assert!(!cut.is_empty());
            // every point of the cut keeps the tool's radius (3 mm) off the line
            let to_segment = |p: Pt, a: Pt, b: Pt| {
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
                dist(p, [a[0] + dx * t, a[1] + dy * t])
            };
            let nearest = |p: Pt| to_segment(p, [0.0, 0.0], [10.0, 0.0]).min(to_segment(p, [10.0, 0.0], [10.0, 10.0]));
            assert!(cut.iter().all(|&p| nearest(p) > 3.0 - 1e-6), "{side:?}: {cut:?}");
        }
    }

    #[test]
    fn a_line_shorter_than_its_inner_caps_is_warned_about_and_not_plunged() {
        let job = Job::default();
        let mut tp = default_toolpath("slot", &ToolLibrary::load(), &job, vec![Guid::from(1)]);
        tp.strategy = Strategy::Slot { side: Side::On, climb: true, caps: Cap::Inner };
        tp.tool.diameter = 6.0;
        tp.compute(&job, &[shape_edit::Item::new(Guid::from(1), shape_edit::Path::new(vec![[10.0, 10.0], [14.0, 10.0]], false))]);
        assert!(!tp.problems.is_empty());
        assert!(tp.moves.is_empty(), "{:?}", tp.moves);
    }
}
