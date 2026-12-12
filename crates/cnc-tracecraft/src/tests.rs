use super::*;

/// A wobble of up to `amount` mm, the same for the same `i` (a ring as a camera traces it).
fn wobble(i: usize, amount: f64) -> f64 {
    let x = (i as u64).wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    ((x >> 33) as f64 / (1u64 << 31) as f64 * 2.0 - 1.0) * amount
}

/// A rectangle `w` × `h` with corners rounded by `r`, every point moved outward by a wobble, a
/// point every ~0.3 mm, turned by `degrees` about the origin.
fn rounded_rect(w: f64, h: f64, r: f64, noise: f64, degrees: f64) -> Vec<P> {
    let mut ring = Vec::new();
    let corners = [(w - r, r, -90.0), (w - r, h - r, 0.0), (r, h - r, 90.0), (r, r, 180.0)];
    for (k, &(cx, cy, from)) in corners.iter().enumerate() {
        let steps = ((r * std::f64::consts::FRAC_PI_2 / 0.3).ceil() as usize).max(1);
        for j in 0..=steps {
            let a: f64 = (from + 90.0 * j as f64 / steps as f64).to_radians();
            ring.push([cx + r * a.cos(), cy + r * a.sin()]);
        }
        // the straight side to the next corner
        let (nx, ny, nfrom) = corners[(k + 1) % 4];
        let a: f64 = (nfrom as f64).to_radians();
        let (end, next) = (*ring.last().unwrap(), [nx + r * a.cos(), ny + r * a.sin()]);
        let len = dist(end, next);
        let parts = (len / 0.3).ceil() as usize;
        ring.extend((1..parts).map(|j| [end[0] + (next[0] - end[0]) * j as f64 / parts as f64, end[1] + (next[1] - end[1]) * j as f64 / parts as f64]));
    }
    shaken(ring, noise, degrees)
}

/// `ring` with each point moved off it by a wobble (along the ring's normal, about), then turned.
fn shaken(ring: Vec<P>, noise: f64, degrees: f64) -> Vec<P> {
    let n = ring.len();
    let (s, c) = degrees.to_radians().sin_cos();
    (0..n)
        .map(|i| {
            let (a, b) = (ring[(i + n - 1) % n], ring[(i + 1) % n]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let len = dx.hypot(dy).max(1e-9);
            let off = wobble(i, noise);
            let p = [ring[i][0] + dy / len * off, ring[i][1] - dx / len * off];
            [p[0] * c - p[1] * s, p[0] * s + p[1] * c]
        })
        .collect()
}

fn arcs_radii(c: &Contour) -> Vec<f64> {
    let n = c.vertices.len();
    (0..n).filter_map(|i| Arc::of(c.vertices[i].p, c.vertices[(i + 1) % n].p, c.vertices[i].bulge).map(|a| a.radius)).collect()
}

#[test]
fn a_rectangle_becomes_four_lines_meeting_at_its_true_corners() {
    // its corners rounded a little, as the trace's smoothing does
    let ring = rounded_rect(60.0, 40.0, 0.5, 0.05, 0.0);
    let c = simplify(&ring, &Settings::default()).expect("a contour");
    assert_eq!(c.counts(), (4, 0), "{c:?}");
    for corner in [[0.0, 0.0], [60.0, 0.0], [60.0, 40.0], [0.0, 40.0]] {
        let nearest = c.vertices.iter().map(|v| dist(v.p, corner)).fold(f64::MAX, f64::min);
        assert!(nearest < 0.15, "a vertex at {corner:?}: off by {nearest}");
    }
}

#[test]
fn a_phone_becomes_four_sides_and_four_corner_arcs() {
    let ring = rounded_rect(70.0, 150.0, 8.0, 0.05, 7.0);
    let s = Settings::default();
    let c = simplify(&ring, &s).expect("a contour");
    assert_eq!(c.counts(), (4, 4), "{c:?}");
    for r in arcs_radii(&c) {
        assert!((r - 8.0).abs() < 0.4, "radius {r}");
    }
    let off = c.deviation(&ring);
    assert!(off < s.tolerance + 0.1, "off the scan by {off}");
}

#[test]
fn a_circle_becomes_two_half_arcs_of_its_radius() {
    let ring: Vec<P> = (0..400).map(|i| (i as f64 / 400.0 * std::f64::consts::TAU).sin_cos()).map(|(s, c)| [30.0 + 20.0 * c, 40.0 + 20.0 * s]).collect();
    let ring = shaken(ring, 0.05, 0.0);
    let c = simplify(&ring, &Settings::default()).expect("a contour");
    assert_eq!(c.counts(), (0, 2));
    for v in &c.vertices {
        assert_eq!(v.bulge.abs(), 1.0);
    }
    for r in arcs_radii(&c) {
        assert!((r - 20.0).abs() < 0.05, "radius {r}");
    }
    assert!(c.deviation(&ring) < 0.15);
}

#[test]
fn a_flat_arc_stays_an_arc_though_a_line_would_keep_within_the_tolerance() {
    // a slab 100 × 30 whose top bows out by 0.25 mm (radius 5 m): less than the tolerance
    let (w, h, r): (f64, f64, f64) = (100.0, 30.0, 5000.0);
    let sag = r - (r * r - (w / 2.0) * (w / 2.0)).sqrt();
    assert!(sag < Settings::default().tolerance);
    let mut ring: Vec<P> = Vec::new();
    ring.extend((0..=333).map(|i| [w * i as f64 / 333.0, 0.0]));
    ring.extend((1..100).map(|i| [w, h * i as f64 / 100.0]));
    ring.extend((0..=333).map(|i| {
        let x = w - w * i as f64 / 333.0;
        [x, h + (r * r - (x - w / 2.0).powi(2)).sqrt() - (r - sag)]
    }));
    ring.extend((1..100).map(|i| [0.0, h - h * i as f64 / 100.0]));
    let ring = shaken(ring, 0.02, 0.0);
    let c = simplify(&ring, &Settings::default()).expect("a contour");
    assert_eq!(c.counts(), (3, 1), "{c:?}");
    let radius = arcs_radii(&c)[0];
    assert!(radius > 2500.0 && radius < 10_000.0, "radius {radius}");
}

#[test]
fn the_contour_as_points_again_follows_its_arcs() {
    let c = full_circle(Circle { centre: [0.0, 0.0], radius: 10.0 }, true);
    let pts = c.points(0.01);
    assert!(pts.len() > 40);
    for p in &pts {
        assert!((p[0].hypot(p[1]) - 10.0).abs() < 1e-9);
    }
    // the way the ring turned is kept: positive area, from x towards y
    assert!(signed_area(&pts) > 0.0);
    assert!(signed_area(&full_circle(Circle { centre: [0.0, 0.0], radius: 10.0 }, false).points(0.01)) < 0.0);
}

#[test]
fn a_ring_too_small_says_nothing() {
    assert!(simplify(&[[0.0, 0.0], [0.3, 0.0], [0.3, 0.3]], &Settings::default()).is_none());
}

#[test]
fn a_slot_becomes_two_lines_and_two_half_circles() {
    // no corner anywhere: lines run into the arcs tangentially, the turning only changes its rate
    let (l, r) = (80.0, 12.0);
    let mut ring: Vec<P> = Vec::new();
    ring.extend((0..267).map(|i| [l * i as f64 / 267.0, 0.0]));
    ring.extend((0..126).map(|i| (-90.0 + 180.0 * i as f64 / 126.0_f64).to_radians()).map(|a| [l + r * a.cos(), r + r * a.sin()]));
    ring.extend((0..267).map(|i| [l - l * i as f64 / 267.0, 2.0 * r]));
    ring.extend((0..126).map(|i| (90.0 + 180.0 * i as f64 / 126.0_f64).to_radians()).map(|a| [r * a.cos(), r + r * a.sin()]));
    let ring = shaken(ring, 0.04, -12.0);
    let s = Settings::default();
    let c = simplify(&ring, &s).expect("a contour");
    assert_eq!(c.counts(), (2, 2), "{c:?}");
    for radius in arcs_radii(&c) {
        assert!((radius - r).abs() < 0.3, "radius {radius}");
    }
    assert!(c.deviation(&ring) < s.tolerance + 0.1, "off by {}", c.deviation(&ring));
}

#[test]
fn any_ring_is_simplified_without_failing_wherever_it_starts() {
    // an ellipse (no corners, no one circle) and a lumpy blob, each started at many points
    let ellipse: Vec<P> = (0..900).map(|i| (i as f64 / 900.0 * std::f64::consts::TAU).sin_cos()).map(|(s, c)| [50.0 * c, 20.0 * s]).collect();
    let blob: Vec<P> = (0..900)
        .map(|i| {
            let a = i as f64 / 900.0 * std::f64::consts::TAU;
            let r = 30.0 + 4.0 * (3.0 * a).sin() + 2.0 * (7.0 * a).cos();
            [r * a.cos(), r * a.sin()]
        })
        .collect();
    for ring in [ellipse, blob, rounded_rect(70.0, 150.0, 8.0, 0.08, 3.0)] {
        let ring = shaken(ring, 0.05, 0.0);
        for start in (0..ring.len()).step_by(37) {
            let mut r = ring.clone();
            r.rotate_left(start);
            for tolerance in [0.05, 0.3, 1.0] {
                let c = simplify(&r, &Settings { tolerance, ..Settings::default() }).expect("a contour");
                assert!(c.vertices.len() >= 2);
            }
        }
    }
}

#[test]
fn a_short_arc_whose_ends_passed_its_middle_still_goes_the_short_way() {
    // a large circle, a short arc of it; its end moved back past the arc's middle point
    let c = Circle { centre: [0.0, 0.0], radius: 500.0 };
    let along: Vec<P> = (0..=10).map(|i| (i as f64 * 0.0004).sin_cos()).map(|(s, k)| [500.0 * k, 500.0 * s]).collect();
    let (a, b) = (along[0], [500.0 * (0.0015_f64).cos(), 500.0 * (0.0015_f64).sin()]);
    let bulge = c.bulge(a, b, &along);
    assert!(bulge.abs() < 0.01, "short, not round the circle: {bulge}");
    // a whole contour of the arc stays near it, not out round the circle
    for p in (Contour { vertices: vec![Vertex { p: a, bulge }, Vertex { p: b, bulge: 0.0 }] }).points(0.01) {
        assert!(p[0] > 499.0, "{p:?}");
    }
}

#[test]
fn a_vertex_taken_out_joins_its_two_pieces_into_one() {
    // the phone: 4 sides and 4 corner arcs; the vertex where the right side meets its upper arc out
    let ring = rounded_rect(70.0, 150.0, 8.0, 0.05, 0.0);
    let s = Settings::default();
    let all = simplify(&ring, &s).expect("a contour");
    assert_eq!(all.vertices.len(), 8);
    let at = all.vertices.iter().map(|v| v.p).find(|p| (p[0] - 70.0).abs() < 0.5 && (p[1] - 8.0).abs() < 1.0).expect("the vertex at (70, 8)");
    let fewer = simplify_dropping(&ring, &s, &[at], 1.0).expect("a contour");
    assert_eq!(fewer.vertices.len(), 7);
    assert!(fewer.vertices.iter().all(|v| dist(v.p, at) > 0.5), "that vertex is gone");
    // a point near no vertex changes nothing
    assert_eq!(simplify_dropping(&ring, &s, &[[35.0, 75.0]], 1.0), Some(all));
}

#[test]
fn a_vertex_taken_out_leaves_its_neighbours_where_they_were_joined_straight() {
    // the phone again; out the vertex where the right side meets its upper arc, and then its
    // neighbour too: no arc may come of it, and no other vertex may move
    let ring = rounded_rect(70.0, 150.0, 8.0, 0.05, 0.0);
    let s = Settings::default();
    let all = simplify(&ring, &s).expect("a contour");
    let n = all.vertices.len();
    let j = all.vertices.iter().position(|v| (v.p[0] - 70.0).abs() < 0.5 && (v.p[1] - 8.0).abs() < 1.0).expect("the vertex at (70, 8)");
    let (before, at, after) = (all.vertices[(j + n - 1) % n].p, all.vertices[j].p, all.vertices[(j + 1) % n].p);
    let fewer = simplify_dropping(&ring, &s, &[at], 1.0).expect("a contour");
    let same = |a: P, b: P| dist(a, b) < 1e-9;
    for v in all.vertices.iter().filter(|v| !same(v.p, at)) {
        assert!(fewer.vertices.iter().any(|w| same(w.p, v.p)), "{:?} stays where it was", v.p);
    }
    let k = fewer.vertices.iter().position(|v| same(v.p, before)).expect("the one before");
    assert_eq!(fewer.vertices[k].bulge, 0.0, "a straight line, no arc");
    assert!(same(fewer.vertices[(k + 1) % fewer.vertices.len()].p, after), "straight on to the one after");
    // the one after out as well: the line runs on from the same vertex to the next
    let next = all.vertices[(j + 2) % n].p;
    let fewer = simplify_dropping(&ring, &s, &[at, after], 1.0).expect("a contour");
    assert_eq!(fewer.vertices.len(), n - 2);
    let k = fewer.vertices.iter().position(|v| same(v.p, before)).expect("the one before");
    assert_eq!(fewer.vertices[k].bulge, 0.0);
    assert!(same(fewer.vertices[(k + 1) % fewer.vertices.len()].p, next));
}
