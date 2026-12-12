use super::{curves_mirrored, place, rotate, scale_point, Dim, DimLine, Flip, Form, Shape};
use crate::geometry::{bounds_of, dist, dist_to_segment, Contour};
use crate::region::Region;
use crate::single_line::{SingleLine, Step};
use crate::Pt;
use serde::{Deserialize, Serialize};

/// How far a letter's curve may stray from the straight segments that stand in for it, in mm:
/// finer than a cutter shows, so even a large letter reads as a smooth curve, not facets.
const FLATNESS: f64 = 0.05;
/// A safety cap on how deep a glyph curve is split (2¹⁰ pieces).
const MAX_GLYPH_DEPTH: u32 = 10;

/// A line (or lines) of text drawn as letter outlines, centred on `center`, each line centred under
/// the one before.
// WHY no alignment of the lines (left, right) and no line spacing of its own any more: both were
// taken out again as making no sense in a drawing; a file that still says "align" or
// "line_spacing" opens, its lines centred and as far apart as the font sets them
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Text {
    pub center: Pt,
    pub text: String,
    /// Height of a capital letter.
    pub height: f64,
    /// Degrees, anticlockwise.
    pub rotation: f64,
    /// The font's full name (see [`crate::fonts`]); empty for the built-in font. A font that is not
    /// installed here is drawn in the built-in one, but the name is kept.
    #[serde(default)]
    pub font: String,
    /// Room added between the letters, in % of `height` (below 0 they come closer).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub letter_spacing: f64,
    /// Letter pairs such as "AV" set as close as the font says.
    // WHY off when missing: a text from before it was there keeps the shape it was milled in
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub kerning: bool,
    /// A stencil (#126): each letter's insides held by bridges, so no island of the sheet falls out.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub stencil: bool,
    /// How wide a stencil's bridges are (mm).
    #[serde(default = "three", skip_serializing_if = "is_three")]
    pub bridge: f64,
}

fn is_zero(v: &f64) -> bool {
    *v == 0.0
}

// WHY 3 mm: as wide as the cutter the program starts with, so a bridge is no slit that cannot be cut
fn three() -> f64 {
    3.0
}

fn is_three(v: &f64) -> bool {
    *v == 3.0
}

/// One letter of a text, upright: its outlines and the line it stands on — the baseline and the cap
/// line (`Text.height` above it).
#[derive(Clone, Debug, PartialEq)]
pub struct Letter {
    pub contours: Vec<Contour>,
    pub baseline: f64,
    pub cap: f64,
}

impl Text {
    pub fn new(center: Pt, text: impl Into<String>, height: f64) -> Self {
        Text { center, text: text.into(), height, rotation: 0.0, font: String::new(), letter_spacing: 0.0, kerning: true, stencil: false, bridge: three() }
    }

    /// Whether its font is a single-line one: its letters are open strokes.
    pub fn single_line(&self) -> bool {
        crate::single_line::find(&self.font).is_some()
    }

    /// How its letters are set.
    fn setting(&self) -> Setting {
        Setting { letter_spacing: self.letter_spacing / 100.0 * self.height, kerning: self.kerning }
    }

    /// The characters of the text its font has no letter for (each once, in the order they come):
    /// they are left as a gap.
    pub fn missing(&self) -> Vec<char> {
        with_typeface(&self.font, |face| {
            let mut out = Vec::new();
            for ch in typed(&self.text).chars().filter(|c| *c != '\n') {
                if face.glyph(ch).is_none() && !out.contains(&ch) {
                    out.push(ch);
                }
            }
            out
        })
    }

    /// The letters one by one, placed around `center` but upright (the rotation left out): what
    /// pouring the text into a shape works on, letter by letter. Blanks carry no outline and are
    /// left out.
    pub fn letters(&self) -> Vec<Letter> {
        self.set()
            .into_iter()
            .map(|(baseline, cs)| Letter {
                contours: cs.into_iter().map(|c| Contour { pts: place(c.pts, self.center, 0.0), closed: c.closed }).collect(),
                baseline: self.center[1] + baseline,
                cap: self.center[1] + baseline + self.height,
            })
            .collect()
    }
}

impl Form for Text {
    fn label(&self) -> &'static str {
        "Text"
    }

    fn contours(&self) -> Vec<Contour> {
        self.outlines()
            .into_iter()
            .map(|c| Contour { pts: place(c.pts, self.center, self.rotation), closed: c.closed })
            .collect()
    }

    /// The capital height, measured up the left side of the writing.
    fn decoration(&self) -> Vec<DimLine> {
        let left = bounds_of(&self.outlines()).map_or(-self.height / 2.0, |(lo, _)| lo[0]);
        let at = |y: f64| rotate([self.center[0] + left, self.center[1] + y], self.center, self.rotation);
        let outward = rotate([-1.0, 0.0], [0.0, 0.0], self.rotation);
        vec![DimLine { dim: Dim::TextHeight, from: at(-self.height / 2.0), to: at(self.height / 2.0), outward }]
    }

    fn translated(&self, dx: f64, dy: f64) -> Self {
        Text { center: [self.center[0] + dx, self.center[1] + dy], ..self.clone() }
    }

    /// A text keeps its proportions and stays a text: pulled one way more than the other, it grows
    /// or shrinks as a whole, by the factor of the way it was pulled more.
    fn scaled(&self, anchor: Pt, sx: f64, sy: f64) -> Shape {
        let (sx, sy) = (sx.abs(), sy.abs());
        let s = if (sx - 1.0).abs() >= (sy - 1.0).abs() { sx } else { sy };
        Text { center: scale_point(self.center, anchor, s, s), height: self.height * s, ..self.clone() }.into()
    }

    fn mirrored(&self, axis: Pt, flip: Flip) -> Shape {
        // mirrored writing isn't text any more
        curves_mirrored(self.contours(), axis, flip)
    }
}

/// Collects glyph outlines from the font, flattening curves into short segments.
struct Outliner {
    contours: Vec<Contour>,
    cur: Vec<Pt>,
    scale: f64,
    dx: f64,
    /// Strokes, not outlines: each is kept open.
    open: bool,
}

impl Outliner {
    fn p(&self, x: f32, y: f32) -> Pt {
        [self.dx + x as f64 * self.scale, y as f64 * self.scale]
    }

    /// The stroke drawn so far kept as it is, open (a single point is no stroke).
    fn end_stroke(&mut self) {
        let c = std::mem::take(&mut self.cur);
        if c.len() > 1 {
            self.contours.push(Contour { pts: c, closed: false });
        }
    }

    /// The strokes of a single-line letter.
    fn strokes(&mut self, steps: &[Step]) {
        use ttf_parser::OutlineBuilder;
        let f = |p: Pt| (p[0] as f32, p[1] as f32);
        for step in steps {
            match *step {
                Step::Move(p) => self.move_to(f(p).0, f(p).1),
                Step::Line(p) => self.line_to(f(p).0, f(p).1),
                Step::Cubic(a, b, c) => self.curve_to(f(a).0, f(a).1, f(b).0, f(b).1, f(c).0, f(c).1),
            }
        }
        self.end_stroke();
    }

    /// Flatten a cubic into points no further than [`FLATNESS`] mm from the true curve, so a big
    /// letter gets as many points as it needs and its round strokes don't look faceted.
    fn flatten_cubic(&mut self, p0: Pt, p1: Pt, p2: Pt, p3: Pt, depth: u32) {
        // far enough from the chord p0..p3 (the control points' distance to it) → split in the middle
        let far = dist_to_segment(p1, p0, p3).max(dist_to_segment(p2, p0, p3));
        if depth >= MAX_GLYPH_DEPTH || far <= FLATNESS {
            self.cur.push(p3);
            return;
        }
        let mid = |a: Pt, b: Pt| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
        let (p01, p12, p23) = (mid(p0, p1), mid(p1, p2), mid(p2, p3));
        let (p012, p123) = (mid(p01, p12), mid(p12, p23));
        let m = mid(p012, p123);
        self.flatten_cubic(p0, p01, p012, m, depth + 1);
        self.flatten_cubic(m, p123, p23, p3, depth + 1);
    }
}

impl ttf_parser::OutlineBuilder for Outliner {
    fn move_to(&mut self, x: f32, y: f32) {
        if self.open {
            self.end_stroke();
        } else if self.cur.len() > 2 {
            let c = std::mem::take(&mut self.cur);
            self.contours.push(Contour::closed(c));
        }
        self.cur.clear();
        let p = self.p(x, y);
        self.cur.push(p);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let p = self.p(x, y);
        self.cur.push(p);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let p0 = *self.cur.last().unwrap_or(&[0.0, 0.0]);
        let (p1, p2) = (self.p(x1, y1), self.p(x, y));
        // a quadratic is the cubic with its two inner points at 1/3 and 2/3 towards the control
        let c1 = [p0[0] + 2.0 / 3.0 * (p1[0] - p0[0]), p0[1] + 2.0 / 3.0 * (p1[1] - p0[1])];
        let c2 = [p2[0] + 2.0 / 3.0 * (p1[0] - p2[0]), p2[1] + 2.0 / 3.0 * (p1[1] - p2[1])];
        self.flatten_cubic(p0, c1, c2, p2, 0);
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let p0 = *self.cur.last().unwrap_or(&[0.0, 0.0]);
        let (p1, p2, p3) = (self.p(x1, y1), self.p(x2, y2), self.p(x, y));
        self.flatten_cubic(p0, p1, p2, p3, 0);
    }
    fn close(&mut self) {
        let mut c = std::mem::take(&mut self.cur);
        if c.len() > 1 && dist(c[0], *c.last().unwrap()) < 1e-6 {
            c.pop();
        }
        if c.len() > 2 {
            self.contours.push(Contour::closed(c));
        }
    }
}

impl Text {
    /// The outlines in the text's font, centred on (0, 0), upright.
    fn outlines(&self) -> Vec<Contour> {
        flat(self.set())
    }

    /// Its letters as set (see [`letters`]), a stencil's with their bridges.
    fn set(&self) -> Vec<(f64, Vec<Contour>)> {
        let set = with_typeface(&self.font, |face| letters(face, &self.text, self.height, &self.setting()));
        if !self.stencil || self.bridge <= 0.0 {
            return set;
        }
        set.into_iter().map(|(baseline, cs)| (baseline, bridged(cs, self.bridge))).collect()
    }
}

/// The letter `contours` with a bridge `width` wide across each of its insides: a strip upright
/// through the inside and on beyond the letter, taken out of it, so the inside joins the sheet
/// around the letter. Open strokes are left as they are.
// WHY upright through the inside's middle: a connected inside reaches across its own middle, so the
// strip always cuts into it, and in the letters' own frame, before a text is turned, so the bridges
// stand as stencil letters have them, top and bottom
fn bridged(contours: Vec<Contour>, width: f64) -> Vec<Contour> {
    let (closed, open): (Vec<Contour>, Vec<Contour>) = contours.into_iter().partition(|c| c.closed);
    let Some((lo, hi)) = bounds_of(&closed) else { return open };
    let mut region = Region::from_contours(&closed);
    // a letter has a handful of insides at most; the cap only guards against a strip that takes
    // nothing out (an inside narrower than the precision of the geometry)
    for _ in 0..32 {
        let Some(inside) = region.rings().into_iter().find(|r| r.hole) else { break };
        let Some((a, b)) = bounds_of(&[Contour::closed(inside.pts)]) else { break };
        let x = (a[0] + b[0]) / 2.0;
        let (half, below, above) = (width / 2.0, lo[1] - width, hi[1] + width);
        let strip = Contour::closed(vec![[x - half, below], [x + half, below], [x + half, above], [x - half, above]]);
        region = region.difference(&Region::from_contours(&[strip]));
    }
    region.rings().into_iter().map(|r| Contour::closed(r.pts)).chain(open).collect()
}

/// `text` in the font `font` (see [`crate::fonts`]), capital height `height`, centred on (0, 0) —
/// for showing what a font looks like. A font not in use is read for this call only and not kept, so
/// many fonts can be looked through.
pub fn preview(font: &str, text: &str, height: f64) -> Vec<Contour> {
    match crate::single_line::find(font) {
        Some(single) => flat(letters(single, text, height, &Setting::default())),
        None => crate::fonts::with_face_once(font, |face| flat(letters(face, text, height, &Setting::default()))),
    }
}

/// Run `f` on the font named `name`: a single-line one built in, else an installed font (see
/// [`crate::fonts::with_face`]).
fn with_typeface<R>(name: &str, f: impl FnOnce(&dyn Typeface) -> R) -> R {
    match crate::single_line::find(name) {
        Some(single) => f(single),
        None => crate::fonts::with_face(name, |face| f(face)),
    }
}

/// What setting letters needs of a font, whether outlines (TrueType, OpenType) or strokes
/// ([`SingleLine`]); a letter is named by its number in the font.
trait Typeface {
    fn glyph(&self, ch: char) -> Option<u32>;
    /// How tall a capital is, and the distance from line to line (font units).
    fn cap(&self) -> f64;
    fn line(&self) -> f64;
    fn advance(&self, g: u32) -> f64;
    /// How much closer (below 0) or further apart the pair is set (font units).
    fn kerning(&self, left: u32, right: u32) -> f64;
    /// The letter drawn into `o`.
    fn draw(&self, g: u32, o: &mut Outliner);
    /// Whether its letters are strokes (kept open) rather than outlines.
    fn strokes(&self) -> bool;
}

impl Typeface for ttf_parser::Face<'_> {
    fn glyph(&self, ch: char) -> Option<u32> {
        self.glyph_index(ch).map(|g| g.0 as u32)
    }
    fn cap(&self) -> f64 {
        // a font that doesn't say (or says 0) gets the usual 70 % of the em
        self.capital_height().filter(|&c| c > 0).map_or(self.units_per_em() as f64 * 0.7, |c| c as f64)
    }
    fn line(&self) -> f64 {
        self.height() as f64
    }
    fn advance(&self, g: u32) -> f64 {
        self.glyph_hor_advance(ttf_parser::GlyphId(g as u16)).unwrap_or(0) as f64
    }
    fn kerning(&self, left: u32, right: u32) -> f64 {
        kerning(self, ttf_parser::GlyphId(left as u16), ttf_parser::GlyphId(right as u16))
    }
    fn draw(&self, g: u32, o: &mut Outliner) {
        self.outline_glyph(ttf_parser::GlyphId(g as u16), o);
    }
    fn strokes(&self) -> bool {
        false
    }
}

impl Typeface for SingleLine {
    fn glyph(&self, ch: char) -> Option<u32> {
        self.glyph_index(ch).map(|g| g as u32)
    }
    fn cap(&self) -> f64 {
        self.cap
    }
    fn line(&self) -> f64 {
        self.line
    }
    fn advance(&self, g: u32) -> f64 {
        SingleLine::glyph(self, g as usize).advance
    }
    fn kerning(&self, left: u32, right: u32) -> f64 {
        SingleLine::kerning(self, left as usize, right as usize)
    }
    fn draw(&self, g: u32, o: &mut Outliner) {
        o.strokes(&SingleLine::glyph(self, g as usize).steps);
    }
    fn strokes(&self) -> bool {
        true
    }
}

fn flat(letters: Vec<(f64, Vec<Contour>)>) -> Vec<Contour> {
    letters.into_iter().flat_map(|(_, cs)| cs).collect()
}

/// How the letters of a text are set: the room added between letters (mm), kerning.
struct Setting {
    letter_spacing: f64,
    kerning: bool,
}

impl Default for Setting {
    fn default() -> Self {
        Setting { letter_spacing: 0.0, kerning: true }
    }
}

/// The text as it is set: a CR (from text pasted from Windows) is no character, a tab is four
/// blanks (#54).
fn typed(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n").replace('\t', "    ")
}

/// How much closer (below 0) or further apart the font sets the letter pair `left` `right`, in its
/// units: from the OpenType 'kern' feature, else from the older 'kern' table.
fn kerning(face: &ttf_parser::Face, left: ttf_parser::GlyphId, right: ttf_parser::GlyphId) -> f64 {
    use ttf_parser::gpos::{PairAdjustment, PositioningSubtable};
    if let Some(gpos) = face.tables().gpos {
        let kern = ttf_parser::Tag::from_bytes(b"kern");
        for feature in gpos.features.into_iter().filter(|f| f.tag == kern) {
            for index in feature.lookup_indices {
                let Some(lookup) = gpos.lookups.get(index) else { continue };
                for sub in lookup.subtables.into_iter::<PositioningSubtable>() {
                    let PositioningSubtable::Pair(pair) = sub else { continue };
                    let found = match pair {
                        PairAdjustment::Format1 { coverage, sets } => coverage.get(left).and_then(|i| sets.get(i)).and_then(|set| set.get(right)),
                        PairAdjustment::Format2 { coverage, classes, matrix } => coverage.contains(left).then(|| matrix.get((classes.0.get(left), classes.1.get(right)))).flatten(),
                    };
                    if let Some((first, _)) = found {
                        return first.x_advance as f64;
                    }
                }
            }
        }
    }
    face.tables()
        .kern
        .and_then(|k| k.subtables.into_iter().filter(|s| s.horizontal && !s.variable && !s.has_cross_stream).find_map(|s| s.glyphs_kerning(left, right)))
        .map_or(0.0, f64::from)
}

/// The letters of `text` in the font `face`, capital height = `height`, set as `setting` says, the
/// whole text centred on (0, 0): each letter's outlines with the baseline (y) of its line. Blanks
/// are left out.
fn letters(face: &dyn Typeface, text: &str, height: f64, setting: &Setting) -> Vec<(f64, Vec<Contour>)> {
    let scale = height / face.cap().max(1.0);
    let line_h = face.line() * scale;
    let blank = face.glyph(' ').map(|g| face.advance(g)).filter(|a| *a > 0.0).map_or(height * 0.5, |a| a * scale);
    let mut o = Outliner { contours: vec![], cur: vec![], scale, dx: 0.0, open: face.strokes() };
    // per line: its width and its letters' outlines
    let mut lines: Vec<(f64, Vec<Vec<Contour>>)> = Vec::new();
    for line in typed(text).split('\n') {
        o.dx = 0.0;
        // WHY: blanks at the end of a line take no room, so the line is centred on what is written
        let mut width = 0.0;
        let mut glyphs = Vec::new();
        let mut before: Option<u32> = None;
        for (k, ch) in line.chars().enumerate() {
            if k > 0 {
                o.dx += setting.letter_spacing;
            }
            match face.glyph(ch) {
                Some(g) => {
                    if let Some(left) = before.filter(|_| setting.kerning) {
                        o.dx += face.kerning(left, g) * scale;
                    }
                    face.draw(g, &mut o);
                    glyphs.push(std::mem::take(&mut o.contours));
                    o.dx += face.advance(g) * scale;
                    before = Some(g);
                }
                // a character the font lacks is a gap as wide as a blank (and a warning on the text)
                None => {
                    o.dx += blank;
                    before = None;
                }
            }
            if !ch.is_whitespace() {
                width = o.dx;
            }
        }
        lines.push((width, glyphs));
    }
    let total_h = height + (lines.len() as f64 - 1.0) * line_h;
    lines
        .into_iter()
        .enumerate()
        .flat_map(|(i, (width, glyphs))| {
            let y0 = total_h / 2.0 - height - i as f64 * line_h;
            let x0 = -width / 2.0;
            glyphs.into_iter().filter(|cs| !cs.is_empty()).map(move |cs| {
                let cs = cs.into_iter().map(|c| Contour { pts: c.pts.iter().map(|p| [p[0] + x0, p[1] + y0]).collect(), closed: c.closed }).collect();
                (y0, cs)
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(t: &Text) -> (f64, f64) {
        let (lo, hi) = bounds_of(&t.contours()).unwrap();
        (lo[0], hi[0])
    }

    /// The left and right end of each line (by its baseline, top line first).
    fn lines(t: &Text) -> Vec<(f64, f64)> {
        let mut by_line: Vec<(f64, f64, f64)> = Vec::new();
        for l in t.letters() {
            let (lo, hi) = bounds_of(&l.contours).unwrap();
            match by_line.iter_mut().find(|(b, ..)| (*b - l.baseline).abs() < 1e-9) {
                Some(line) => {
                    line.1 = line.1.min(lo[0]);
                    line.2 = line.2.max(hi[0]);
                }
                None => by_line.push((l.baseline, lo[0], hi[0])),
            }
        }
        by_line.into_iter().map(|(_, a, b)| (a, b)).collect()
    }

    #[test]
    fn a_text_from_before_keeps_its_setting_and_a_new_one_is_kerned() {
        let old: Text = serde_json::from_str(r#"{"center":[0,0],"text":"AV","height":10,"rotation":0}"#).unwrap();
        assert_eq!((old.letter_spacing, old.kerning), (0.0, false), "it is laid out as it was milled");
        assert!(Text::new([0.0, 0.0], "AV", 10.0).kerning);
        let written = serde_json::to_string(&Text { kerning: false, ..Text::new([0.0, 0.0], "A", 10.0) }).unwrap();
        assert!(!written.contains("align") && !written.contains("spacing") && !written.contains("kerning"), "nothing new is written that is as before: {written}");
    }

    #[test]
    fn the_lines_stand_centred_under_each_other_also_in_a_file_that_still_says_how_they_were_aligned_and_spaced() {
        let middle = |t: &Text| lines(t).iter().map(|(a, b)| (a + b) / 2.0).collect::<Vec<_>>();
        let text = Text::new([50.0, 20.0], "AAAA\nA", 10.0);
        let m = middle(&text);
        assert!(m.iter().all(|x| (x - 50.0).abs() < 1e-9), "{m:?}");
        let old: Text = serde_json::from_str(r#"{"center":[50,20],"text":"AAAA\nA","height":10,"rotation":0,"kerning":true,"align":"Left","line_spacing":200}"#).expect("it opens");
        assert_eq!(old, text, "as far apart as the font sets them");
        let written = serde_json::to_string(&old).unwrap();
        assert!(!written.contains("align") && !written.contains("line_spacing"), "{written}");
    }

    #[test]
    fn letter_spacing_adds_room_between_letters() {
        let plain = Text::new([0.0, 0.0], "HH", 10.0);
        let spaced = Text { letter_spacing: 20.0, ..plain.clone() };
        let (a, b) = (span(&plain), span(&spaced));
        assert!(((b.1 - b.0) - (a.1 - a.0) - 2.0).abs() < 1e-9, "20 % of 10 mm between the two letters: {a:?} {b:?}");
    }

    #[test]
    fn kerning_sets_a_pair_like_av_closer() {
        let kerned = Text::new([0.0, 0.0], "AV", 10.0);
        let loose = Text { kerning: false, ..kerned.clone() };
        let (a, b) = (span(&kerned), span(&loose));
        assert!(a.1 - a.0 < b.1 - b.0 - 0.1, "{a:?} {b:?}");
        let hh = Text::new([0.0, 0.0], "HH", 10.0);
        assert_eq!(span(&hh), span(&Text { kerning: false, ..hh.clone() }), "a pair the font does not kern stays");
    }

    #[test]
    fn a_cr_is_no_character_a_tab_is_four_blanks_and_trailing_blanks_take_no_room() {
        let shape = |s: &str| Text::new([0.0, 0.0], s, 10.0).contours();
        assert_eq!(shape("A\r\nB"), shape("A\nB"));
        assert_eq!(shape("A\tB"), shape("A    B"));
        assert_eq!(shape("A  "), shape("A"), "still centred on what is written");
    }

    #[test]
    fn characters_the_font_lacks_are_named() {
        assert_eq!(Text::new([0.0, 0.0], "A😀B😀\n中", 10.0).missing(), vec!['😀', '中']);
        assert!(Text::new([0.0, 0.0], "AB\r\n\tC", 10.0).missing().is_empty(), "a CR and a tab are no letters to lack");
    }

    #[test]
    fn a_text_in_a_single_line_font_is_open_strokes_as_high_as_asked_with_umlauts() {
        assert_eq!(crate::single_line::all().len(), 2);
        for f in crate::single_line::all() {
            let t = Text { font: f.name.clone(), ..Text::new([10.0, 5.0], "Häuser Öl Süß", 12.0) };
            assert!(t.single_line());
            let cs = t.contours();
            assert!(!cs.is_empty() && cs.iter().all(|c| !c.closed && c.pts.len() >= 2), "{}: open strokes only", f.name);
            assert!(t.missing().is_empty(), "{} has every letter", f.name);
            // a capital stands as high as the text is
            let h = Text { font: f.name.clone(), ..Text::new([0.0, 0.0], "H", 12.0) };
            let (lo, hi) = bounds_of(&h.contours()).unwrap();
            assert!((hi[1] - lo[1] - 12.0).abs() < 0.5, "{}: {lo:?} {hi:?}", f.name);
        }
        let t = Text { font: "Twin Sans".into(), ..Text::new([0.0, 0.0], "A中", 10.0) };
        assert_eq!(t.missing(), vec!['中'], "what it lacks is named, as for any font");
        // a single-line font that brings kerning sets its pairs closer, as an outline font does
        let width = |kerning| {
            let t = Text { font: "Relief SingleLine".into(), kerning, ..Text::new([0.0, 0.0], "AV", 10.0) };
            let (lo, hi) = bounds_of(&t.contours()).unwrap();
            hi[0] - lo[0]
        };
        assert!(width(true) < width(false) - 0.5, "{} {}", width(true), width(false));
        assert!(!Text::new([0.0, 0.0], "A", 10.0).single_line());
    }

    #[test]
    fn a_stencil_has_no_islands_and_a_single_line_text_stays_strokes() {
        let holes = |t: &Text| Region::from_contours(&t.contours()).rings().iter().filter(|r| r.hole).count();
        let plain = Text::new([0.0, 0.0], "OBA8e", 30.0);
        assert!(holes(&plain) >= 6, "the letters have their insides");
        let stencil = Text { stencil: true, ..plain.clone() };
        assert_eq!(holes(&stencil), 0, "every inside held by a bridge");
        let area = |t: &Text| Region::from_contours(&t.contours()).area();
        assert!(area(&stencil) < area(&plain) && area(&stencil) > 0.7 * area(&plain), "the bridges take a little: {} of {}", area(&stencil), area(&plain));
        // a wider bridge takes more, and turned the text keeps its bridges
        assert!(area(&Text { bridge: 6.0, ..stencil.clone() }) < area(&stencil));
        assert_eq!(holes(&Text { rotation: 30.0, ..stencil.clone() }), 0);
        // letters without insides are left alone
        let ll = Text::new([0.0, 0.0], "LT", 30.0);
        assert!((area(&Text { stencil: true, ..ll.clone() }) - area(&ll)).abs() < 1e-6);
        let single = Text { font: "Twin Sans".into(), stencil: true, ..plain.clone() };
        assert!(single.contours().iter().all(|c| !c.closed), "strokes have no insides to bridge");
        // what is written: nothing for a text that is no stencil, the width only when not 3 mm
        let written = |t: &Text| serde_json::to_string(t).unwrap();
        assert!(!written(&plain).contains("stencil") && !written(&plain).contains("bridge"));
        assert!(written(&stencil).contains("\"stencil\":true") && !written(&stencil).contains("bridge"));
        let read: Text = serde_json::from_str(r#"{"center":[0,0],"text":"O","height":10,"rotation":0}"#).unwrap();
        assert_eq!((read.stencil, read.bridge), (false, 3.0));
    }

    #[test]
    fn a_text_pulled_one_way_stays_a_text_and_keeps_its_proportions() {
        let text = Text { font: "Some Font".into(), ..Text::new([0.0, 0.0], "Ab", 10.0) };
        let wider = text.scaled([0.0, 0.0], 2.0, 1.0);
        assert_eq!(wider, Text { height: 20.0, ..text.clone() }.into(), "wider: as a whole, text and font kept");
        let lower = text.scaled([10.0, 0.0], 1.0, 0.5);
        assert_eq!(lower, Text { center: [5.0, 0.0], height: 5.0, ..text.clone() }.into(), "about where it is held");
        let corner = text.scaled([0.0, 0.0], 1.2, 3.0);
        assert!(matches!(corner, Shape::Text(t) if (t.height - 30.0).abs() < 1e-9), "by the way it was pulled more");
    }
}
