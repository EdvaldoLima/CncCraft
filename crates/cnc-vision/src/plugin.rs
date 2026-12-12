//! A scanned tool kept as a plugin: a plugin without values that draws the outline and its holes
//! as they were scanned, so it can be put into any drawing again, always in its true size.

use crate::Mm;

/// One edge of a scanned shape as it is to be in the drawing (y up, the middle of its box at 0).
#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    Circle { centre: Mm, radius: f64 },
    /// A closed Bezier path.
    Path(Vec<Point>),
}

/// A point of a [`Piece::Path`] with its handles: the one the path comes in along and the one it
/// leaves along (where they lie, not from the point). A handle on its point: a corner on that side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub pos: Mm,
    pub into: Mm,
    pub out: Mm,
}

impl Piece {
    /// Its edge as points, each piece of a path cut into `parts` straight ones (a circle into 4 × `parts`).
    fn points(&self, parts: usize) -> Vec<Mm> {
        match self {
            Piece::Circle { centre, radius } => {
                let n = 4 * parts;
                (0..n).map(|i| std::f64::consts::TAU * i as f64 / n as f64).map(|a| [centre[0] + radius * a.cos(), centre[1] + radius * a.sin()]).collect()
            }
            Piece::Path(points) => {
                let mut out = Vec::new();
                for (i, a) in points.iter().enumerate() {
                    let b = points[(i + 1) % points.len()];
                    for k in 0..parts {
                        let t = k as f64 / parts as f64;
                        let u = 1.0 - t;
                        let at = |j: usize| u * u * u * a.pos[j] + 3.0 * u * u * t * a.out[j] + 3.0 * u * t * t * b.into[j] + t * t * t * b.pos[j];
                        out.push([at(0), at(1)]);
                    }
                }
                out
            }
        }
    }
}

/// The source of the plugin `name` (with the help text `help`) that draws `pieces`, the outer
/// edge first, then the holes. Its icon is the shape itself, made small.
pub fn source(name: &str, help: &str, pieces: &[Piece]) -> String {
    // WHY no "-0" and no trailing zeros: the source is read by people too (in the plugin editor)
    let n = |v: f64| if v.abs() < 5e-4 { "0".to_string() } else { format!("{v:.3}").trim_end_matches('0').trim_end_matches('.').to_string() };
    let mut draw = String::new();
    for (i, piece) in pieces.iter().enumerate() {
        let what = if i == 0 { "outline".to_string() } else { format!("hole {i}") };
        draw += &match piece {
            Piece::Circle { centre, radius } => format!("    cad.circle(\"{what}\", {}, {}, {});\n", n(centre[0]), n(centre[1]), n(*radius)),
            Piece::Path(points) => {
                let point = |p: &Point| {
                    // WHY a handle left out where it is on its point: a plugin takes a missing
                    // handle for a corner on that side
                    let handle = |key: &str, h: Mm| ((h[0] - p.pos[0]).hypot(h[1] - p.pos[1]) > 1e-6).then(|| format!(", {key}: [{}, {}]", n(h[0] - p.pos[0]), n(h[1] - p.pos[1])));
                    match (handle("in", p.into), handle("out", p.out)) {
                        (None, None) => format!("[{}, {}]", n(p.pos[0]), n(p.pos[1])),
                        (a, b) => format!("{{ x: {}, y: {}{}{} }}", n(p.pos[0]), n(p.pos[1]), a.unwrap_or_default(), b.unwrap_or_default()),
                    }
                };
                format!("    cad.polygon(\"{what}\", [{}]);\n", points.iter().map(point).collect::<Vec<_>>().join(", "))
            }
        };
    }
    let rings: Vec<Vec<Mm>> = pieces.iter().map(|p| p.points(16)).collect();
    let [w, h] = size(&rings);
    format!(
        "// Scanned with CncCraft: {w:.1} × {h:.1} mm. It has no values: the outline is the tool's, in its true size.\nexport default {{\n  name: {},\n  help: {},\n\n  params: {{}},\n\n  icon(pen) {{\n{}  }},\n\n  draw(_, cad) {{\n{draw}  }},\n}};\n",
        js_string(name),
        js_string(help),
        icon(&rings)
    )
}

/// The box of `rings`: its lowest and highest corner.
fn bounds(rings: &[Vec<Mm>]) -> (Mm, Mm) {
    let all = rings.iter().flatten();
    let lo = all.clone().fold([f64::MAX; 2], |a, p| [a[0].min(p[0]), a[1].min(p[1])]);
    let hi = all.fold([f64::MIN; 2], |a, p| [a[0].max(p[0]), a[1].max(p[1])]);
    (lo, hi)
}

fn size(rings: &[Vec<Mm>]) -> [f64; 2] {
    let (lo, hi) = bounds(rings);
    [(hi[0] - lo[0]).max(0.0), (hi[1] - lo[1]).max(0.0)]
}

/// The icon: the shape (`rings`, the outer edge first, y up) fitted into the icon's 20 × 20 (y down
/// there), with few points.
fn icon(rings: &[Vec<Mm>]) -> String {
    let [w, h] = size(rings);
    let k = 20.0 / w.max(h).max(1e-9);
    let (lo, hi) = bounds(rings);
    let c = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
    let small = |r: &[Mm]| -> String {
        let few = spare(r, 0.4 / k);
        few.iter().map(|p| format!("[{:.1}, {:.1}]", (p[0] - c[0]) * k, -(p[1] - c[1]) * k)).collect::<Vec<_>>().join(", ")
    };
    let mut out = String::new();
    for (i, ring) in rings.iter().enumerate() {
        out += &format!("    pen.{}([{}]);\n", if i == 0 { "solid" } else { "hollow" }, small(ring));
    }
    out
}

/// `ring` with the points it can do without, none more than `tolerance` off it.
fn spare(ring: &[Mm], tolerance: f64) -> Vec<Mm> {
    use geo::Simplify;
    let mut line: Vec<geo::Coord> = ring.iter().map(|p| geo::coord! { x: p[0], y: p[1] }).collect();
    line.extend(line.first().copied());
    let mut few: Vec<Mm> = geo::LineString::new(line).simplify(tolerance).0.into_iter().map(|c| [c.x, c.y]).collect();
    few.pop();
    few
}

/// `text` as a JavaScript string.
fn js_string(text: &str) -> String {
    let mut out = String::from('"');
    for c in text.chars() {
        match c {
            '"' => out += "\\\"",
            '\\' => out += "\\\\",
            '\n' => out += "\\n",
            c if (c as u32) < 0x20 => out += &format!("\\u{:04x}", c as u32),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plugin_draws_the_paths_and_circles_true_to_size_and_has_no_values() {
        let corner = |x: f64, y: f64| Point { pos: [x, y], into: [x, y], out: [x, y] };
        // a bar 60 × 20, its right end a half circle (two quarters with handles), and a round hole
        let k = 10.0 * 0.5523;
        let outer = Piece::Path(vec![
            corner(-30.0, -10.0),
            Point { pos: [20.0, -10.0], into: [20.0, -10.0], out: [20.0 + k, -10.0] },
            Point { pos: [30.0, 0.0], into: [30.0, -k], out: [30.0, k] },
            Point { pos: [20.0, 10.0], into: [20.0 + k, 10.0], out: [20.0, 10.0] },
            corner(-30.0, 10.0),
        ]);
        let hole = Piece::Circle { centre: [-15.0, 0.0], radius: 4.0 };
        let text = source("Maulschlüssel \"13\"", "Gescannt", &[outer, hole]);
        assert!(text.contains("cad.circle(\"hole 1\", -15, 0, 4)"), "the hole a circle, as shown:\n{text}");
        assert!(text.contains("{ x: 30, y: 0, in: [0, -5.523], out: [0, 5.523] }"), "the round end with its handles:\n{text}");
        assert!(text.contains("[-30, -10]"), "a corner a plain point");
        let plugin = cnc_plugins::Plugin::load(&text).expect("it loads");
        assert_eq!(plugin.name, "Maulschlüssel \"13\"");
        assert!(plugin.params.is_empty(), "nothing to set: the size is the tool's");
        assert!(!plugin.icon.is_empty());
        let drawn = plugin.draw(&Default::default()).unwrap();
        assert_eq!(drawn.len(), 2, "the outline and its hole");
        assert_eq!(drawn[0].points.len(), 5, "the points as shown, no more");
        assert_eq!(drawn[0].points[2].into, Some([0.0, -k]));
        let xs: Vec<f64> = drawn[0].points.iter().map(|v| v.pos[0]).collect();
        let span = xs.iter().cloned().fold(f64::MIN, f64::max) - xs.iter().cloned().fold(f64::MAX, f64::min);
        assert_eq!(span, 60.0, "true to size");
    }
}
