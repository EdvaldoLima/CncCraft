//! Reading SVG drawings into shapes. The file itself (styles, transforms, `<use>`, units, basic
//! shapes, arcs) is worked out by `usvg`, which leaves plain paths of lines and Bezier curves; here
//! they become curves in millimetres. Plain logic without a window, so it can be tested.
//!
//! A path of straight lines becomes a polyline, one with curves an exact spline. Whether a path was
//! filled or stroked makes no difference: its outline is what is milled. Text and pictures are left
//! out and counted (text is to be turned into paths in the drawing program first).

use super::Import;
use shape_edit::geometry::dist;
use shape_edit::{Path, Shape, Spline, SplineNode};
use usvg::tiny_skia_path::PathSegment;

type Pt = [f64; 2];

/// What `usvg` measures in: CSS pixels, 96 to the inch.
const MM_PER_PX: f64 = 25.4 / 96.0;
/// Closer than this (mm), a path's last point is its first.
const SAME: f64 = 1e-6;

pub fn read(bytes: &[u8]) -> Result<Import, String> {
    let tree = usvg::Tree::from_data(bytes, &usvg::Options::default()).map_err(|e| e.to_string())?;
    let height = tree.size().height() as f64;
    // SVG counts y downwards, the drawing upwards: the top of the page is its height
    let place = |x: f32, y: f32| [x as f64 * MM_PER_PX, (height - y as f64) * MM_PER_PX];
    let mut shapes = Vec::new();
    collect(tree.root(), &place, &mut shapes);
    let (unit, mut skipped) = what_the_file_says(bytes);
    skipped.retain(|(_, n)| *n > 0);
    Ok(Import { shapes, version: String::new(), unit, skipped, layers: Vec::new() })
}

fn collect(group: &usvg::Group, place: &dyn Fn(f32, f32) -> Pt, out: &mut Vec<Shape>) {
    for node in group.children() {
        match node {
            usvg::Node::Group(g) => collect(g, place, out),
            usvg::Node::Path(p) if p.is_visible() => {
                let Some(data) = p.data().clone().transform(p.abs_transform()) else { continue };
                out.extend(shapes_of(&data, place));
            }
            _ => {}
        }
    }
}

/// One shape per sub-path.
fn shapes_of(data: &usvg::tiny_skia_path::Path, place: &dyn Fn(f32, f32) -> Pt) -> Vec<Shape> {
    let mut out = Vec::new();
    let mut nodes: Vec<SplineNode> = Vec::new();
    let mut curved = false;
    let finish = |nodes: &mut Vec<SplineNode>, curved: &mut bool, closed: bool, out: &mut Vec<Shape>| {
        let mut taken = std::mem::take(nodes);
        // a closed path that ends where it began: that end is the beginning
        if closed && taken.len() > 1 && dist(taken[0].pos, taken[taken.len() - 1].pos) < SAME {
            let last = taken.pop().expect("there is a last node");
            taken[0].cp_in = last.cp_in;
        }
        if taken.len() >= 2 {
            for n in &mut taken {
                n.smooth = smooth(n);
            }
            out.push(if *curved { Spline::new(taken, closed).into() } else { Path::new(taken.iter().map(|n| n.pos).collect(), closed).into() });
        }
        *curved = false;
    };
    for seg in data.segments() {
        match seg {
            PathSegment::MoveTo(p) => {
                finish(&mut nodes, &mut curved, false, &mut out);
                nodes.push(SplineNode::corner(place(p.x, p.y)));
            }
            PathSegment::LineTo(p) => nodes.push(SplineNode::corner(place(p.x, p.y))),
            PathSegment::QuadTo(c, p) => {
                // the same curve as a cubic: its handles two thirds of the way to the control point
                let Some(from) = nodes.last().map(|n| n.pos) else { continue };
                let (c, to) = (place(c.x, c.y), place(p.x, p.y));
                let third = |a: Pt| [a[0] + (c[0] - a[0]) * 2.0 / 3.0, a[1] + (c[1] - a[1]) * 2.0 / 3.0];
                cubic(&mut nodes, third(from), third(to), to);
                curved = true;
            }
            PathSegment::CubicTo(c1, c2, p) => {
                cubic(&mut nodes, place(c1.x, c1.y), place(c2.x, c2.y), place(p.x, p.y));
                curved = true;
            }
            PathSegment::Close => finish(&mut nodes, &mut curved, true, &mut out),
        }
    }
    finish(&mut nodes, &mut curved, false, &mut out);
    out
}

fn cubic(nodes: &mut Vec<SplineNode>, c1: Pt, c2: Pt, to: Pt) {
    if let Some(last) = nodes.last_mut() {
        last.cp_out = c1;
    }
    nodes.push(SplineNode { pos: to, cp_in: c2, cp_out: to, smooth: false });
}

/// Smooth when the two handles lie on one line through the point, on either side of it.
fn smooth(n: &SplineNode) -> bool {
    let (a, b) = ([n.cp_in[0] - n.pos[0], n.cp_in[1] - n.pos[1]], [n.cp_out[0] - n.pos[0], n.cp_out[1] - n.pos[1]]);
    let (la, lb) = (a[0].hypot(a[1]), b[0].hypot(b[1]));
    la > SAME && lb > SAME && (a[0] * b[1] - a[1] * b[0]).abs() <= 1e-6 * la * lb && a[0] * b[0] + a[1] * b[1] < 0.0
}

/// The unit the file gives its size in, and what `usvg` leaves out that the person should hear of.
/// A file without a unit is in pixels, taken as 96 to the inch (as Inkscape and browsers do).
fn what_the_file_says(bytes: &[u8]) -> (&'static str, Vec<(String, usize)>) {
    let text = String::from_utf8_lossy(bytes);
    let Ok(doc) = usvg::roxmltree::Document::parse_with_options(&text, usvg::roxmltree::ParsingOptions { allow_dtd: true, ..Default::default() }) else { return ("px (96 dpi)", vec![]) };
    let root = doc.root_element();
    let width = root.attribute("width").unwrap_or("").trim();
    let unit = ["mm", "cm", "in", "pt", "pc"].into_iter().find(|u| width.ends_with(u)).unwrap_or("px (96 dpi)");
    let count = |tag: &str| doc.descendants().filter(|n| n.tag_name().name() == tag).count();
    (unit, vec![("Text".to_string(), count("text")), ("Bild".to_string(), count("image"))])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn svg(size: &str, body: &str) -> Vec<u8> {
        format!(r#"<svg xmlns="http://www.w3.org/2000/svg" {size}>{body}</svg>"#).into_bytes()
    }

    fn near(a: Pt, b: Pt) -> bool {
        dist(a, b) < 1e-3
    }

    #[test]
    fn a_drawing_in_millimetres_keeps_its_sizes_and_stands_the_right_way_up() {
        // as Inkscape writes it: the page in mm, the drawing in user units of one mm
        let imp = read(&svg(r#"width="100mm" height="50mm" viewBox="0 0 100 50""#, r#"<rect x="10" y="5" width="30" height="20"/>"#)).unwrap();
        assert_eq!((imp.unit, imp.shapes.len()), ("mm", 1));
        let (lo, hi) = imp.shapes[0].bounds().unwrap();
        assert!(near(lo, [10.0, 25.0]) && near(hi, [40.0, 45.0]), "{lo:?} {hi:?}");
        assert!(matches!(&imp.shapes[0], Shape::Path(p) if p.closed && p.points.len() == 4), "{:?}", imp.shapes[0]);
    }

    #[test]
    fn a_file_without_a_unit_is_taken_at_96_to_the_inch_and_says_so() {
        let imp = read(&svg(r#"width="96" height="96""#, r#"<path d="M0 0 L96 0"/>"#)).unwrap();
        assert_eq!(imp.unit, "px (96 dpi)");
        let (lo, hi) = imp.shapes[0].bounds().unwrap();
        assert!(near([hi[0] - lo[0], 0.0], [25.4, 0.0]), "an inch long: {lo:?} {hi:?}");
    }

    #[test]
    fn transforms_and_uses_are_followed() {
        let body = r##"<defs><path id="l" d="M0 0 L10 0"/></defs><g transform="translate(20 0) scale(2)"><use href="#l"/></g>"##;
        let imp = read(&svg(r#"width="100mm" height="100mm" viewBox="0 0 100 100""#, body)).unwrap();
        let (lo, hi) = imp.shapes[0].bounds().unwrap();
        assert!(near(lo, [20.0, 100.0]) && near(hi, [40.0, 100.0]), "{lo:?} {hi:?}");
    }

    #[test]
    fn curves_stay_exact_splines_and_a_circle_closes() {
        let body = r#"<circle cx="50" cy="50" r="20"/><path d="M0 90 Q10 70 20 90"/>"#;
        let imp = read(&svg(r#"width="100mm" height="100mm" viewBox="0 0 100 100""#, body)).unwrap();
        assert_eq!(imp.shapes.len(), 2);
        let Shape::Spline(circle) = &imp.shapes[0] else { panic!("{:?}", imp.shapes[0]) };
        assert!(circle.closed && circle.nodes.iter().all(|n| n.smooth));
        let (lo, hi) = imp.shapes[0].bounds().unwrap();
        assert!(near(lo, [30.0, 30.0]) && near(hi, [70.0, 70.0]), "{lo:?} {hi:?}");
        let Shape::Spline(arch) = &imp.shapes[1] else { panic!("{:?}", imp.shapes[1]) };
        assert!(!arch.closed && arch.nodes.len() == 2);
        // the top of the arch: halfway between the ends and the control point
        let top = imp.shapes[1].bounds().unwrap().1[1];
        assert!((top - 20.0).abs() < 0.05, "{top}");
    }

    #[test]
    fn text_and_pictures_are_left_out_and_told() {
        let body = r#"<text x="0" y="10">Hallo</text><path d="M0 0 L5 5"/>"#;
        let imp = read(&svg(r#"width="10mm" height="10mm" viewBox="0 0 10 10""#, body)).unwrap();
        assert_eq!(imp.shapes.len(), 1);
        assert_eq!(imp.skipped, [("Text".to_string(), 1)]);
        assert!(read(b"no svg").is_err());
    }
}
