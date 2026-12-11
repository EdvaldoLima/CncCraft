use super::{curves_mirrored, place, rotate, scale_point, Dim, DimLine, Flip, Form, Shape};
use crate::geometry::{bounds_of, dist, dist_to_segment, Contour};
use crate::Pt;
use serde::{Deserialize, Serialize};

/// How far a letter's curve may stray from the straight segments that stand in for it, in mm:
/// finer than a cutter shows, so even a large letter reads as a smooth curve, not facets.
const FLATNESS: f64 = 0.05;
/// A safety cap on how deep a glyph curve is split (2¹⁰ pieces).
const MAX_GLYPH_DEPTH: u32 = 10;

/// How the lines of a text line up with each other (#116).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextAlign {
    Left,
    #[default]
    Center,
    Right,
}

/// A line (or lines) of text drawn as letter outlines, centred on `center`.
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
    /// How the lines line up with each other; the text as a whole stays centred on `center`.
    #[serde(default, skip_serializing_if = "is_centred")]
    pub align: TextAlign,
    /// Room added between the letters, in % of `height` (below 0 they come closer).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub letter_spacing: f64,
    /// The distance from one line to the next, in % of the font's own.
    #[serde(default = "hundred", skip_serializing_if = "is_hundred")]
    pub line_spacing: f64,
    /// Letter pairs such as "AV" set as close as the font says.
    // WHY off when missing: a text from before it was there keeps the shape it was milled in
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub kerning: bool,
}

fn is_centred(a: &TextAlign) -> bool {
    *a == TextAlign::Center
}

fn is_zero(v: &f64) -> bool {
    *v == 0.0
}

fn hundred() -> f64 {
    100.0
}

fn is_hundred(v: &f64) -> bool {
    *v == 100.0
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
        Text { center, text: text.into(), height, rotation: 0.0, font: String::new(), align: TextAlign::Center, letter_spacing: 0.0, line_spacing: 100.0, kerning: true }
    }

    /// How its letters are set.
    fn setting(&self) -> Setting {
        Setting { align: self.align, letter_spacing: self.letter_spacing / 100.0 * self.height, line_spacing: self.line_spacing / 100.0, kerning: self.kerning }
    }

    /// The characters of the text its font has no letter for (each once, in the order they come):
    /// they are left as a gap.
    pub fn missing(&self) -> Vec<char> {
        crate::fonts::with_face(&self.font, |face| {
            let mut out = Vec::new();
            for ch in typed(&self.text).chars().filter(|c| *c != '\n') {
                if face.glyph_index(ch).is_none() && !out.contains(&ch) {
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
        crate::fonts::with_face(&self.font, |face| letters(face, &self.text, self.height, &self.setting()))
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
}

impl Outliner {
    fn p(&self, x: f32, y: f32) -> Pt {
        [self.dx + x as f64 * self.scale, y as f64 * self.scale]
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
        if self.cur.len() > 2 {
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
        crate::fonts::with_face(&self.font, |face| flat(letters(face, &self.text, self.height, &self.setting())))
    }
}

/// `text` in the font `font` (see [`crate::fonts`]), capital height `height`, centred on (0, 0) —
/// for showing what a font looks like. A font not in use is read for this call only and not kept, so
/// many fonts can be looked through.
pub fn preview(font: &str, text: &str, height: f64) -> Vec<Contour> {
    crate::fonts::with_face_once(font, |face| flat(letters(face, text, height, &Setting::default())))
}

fn flat(letters: Vec<(f64, Vec<Contour>)>) -> Vec<Contour> {
    letters.into_iter().flat_map(|(_, cs)| cs).collect()
}

/// How the letters of a text are set: the lines' alignment, the room added between letters (mm),
/// the line distance as a share of the font's own, kerning.
struct Setting {
    align: TextAlign,
    letter_spacing: f64,
    line_spacing: f64,
    kerning: bool,
}

impl Default for Setting {
    fn default() -> Self {
        Setting { align: TextAlign::Center, letter_spacing: 0.0, line_spacing: 1.0, kerning: true }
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
fn letters(face: &ttf_parser::Face, text: &str, height: f64, setting: &Setting) -> Vec<(f64, Vec<Contour>)> {
    // the capital height from the font; a font that doesn't say (or says 0) gets the usual 70 % of the em
    let cap = face.capital_height().filter(|&c| c > 0).map_or(face.units_per_em() as f64 * 0.7, |c| c as f64);
    let scale = height / cap.max(1.0);
    let line_h = face.height() as f64 * scale * setting.line_spacing;
    let blank = face.glyph_index(' ').and_then(|g| face.glyph_hor_advance(g)).map_or(height * 0.5, |a| a as f64 * scale);
    let mut o = Outliner { contours: vec![], cur: vec![], scale, dx: 0.0 };
    // per line: its width and its letters' outlines
    let mut lines: Vec<(f64, Vec<Vec<Contour>>)> = Vec::new();
    for line in typed(text).split('\n') {
        o.dx = 0.0;
        // WHY: blanks at the end of a line take no room, so the line is centred (or right-aligned) on what is written
        let mut width = 0.0;
        let mut glyphs = Vec::new();
        let mut before: Option<ttf_parser::GlyphId> = None;
        for (k, ch) in line.chars().enumerate() {
            if k > 0 {
                o.dx += setting.letter_spacing;
            }
            match face.glyph_index(ch) {
                Some(g) => {
                    if let Some(left) = before.filter(|_| setting.kerning) {
                        o.dx += kerning(face, left, g) * scale;
                    }
                    face.outline_glyph(g, &mut o);
                    glyphs.push(std::mem::take(&mut o.contours));
                    o.dx += face.glyph_hor_advance(g).unwrap_or(0) as f64 * scale;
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
    let widest = lines.iter().map(|(w, _)| *w).fold(0.0, f64::max);
    lines
        .into_iter()
        .enumerate()
        .flat_map(|(i, (width, glyphs))| {
            let y0 = total_h / 2.0 - height - i as f64 * line_h;
            // the block of lines is centred; each line sits in it as the text is aligned
            let x0 = match setting.align {
                TextAlign::Left => -widest / 2.0,
                TextAlign::Center => -width / 2.0,
                TextAlign::Right => widest / 2.0 - width,
            };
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
        assert_eq!((old.align, old.letter_spacing, old.line_spacing, old.kerning), (TextAlign::Center, 0.0, 100.0, false), "it is laid out as it was milled");
        assert!(Text::new([0.0, 0.0], "AV", 10.0).kerning);
        let written = serde_json::to_string(&Text { kerning: false, ..Text::new([0.0, 0.0], "A", 10.0) }).unwrap();
        assert!(!written.contains("align") && !written.contains("spacing") && !written.contains("kerning"), "nothing new is written that is as before: {written}");
    }

    #[test]
    fn lines_line_up_left_right_or_in_the_middle_and_the_block_stays_where_it_is() {
        let t = |align| Text { align, ..Text::new([50.0, 20.0], "AAAA\nA", 10.0) };
        let left = lines(&t(TextAlign::Left));
        assert!((left[0].0 - left[1].0).abs() < 1e-9, "{left:?}");
        let right = lines(&t(TextAlign::Right));
        assert!((right[0].1 - right[1].1).abs() < 1e-9, "{right:?}");
        let middle = lines(&t(TextAlign::Center));
        assert!(((middle[0].0 + middle[0].1) - (middle[1].0 + middle[1].1)).abs() < 1e-9, "{middle:?}");
        // the long line is where it was: the block does not move
        for (a, b) in [(&left, &middle), (&right, &middle)] {
            assert!((a[0].0 - b[0].0).abs() < 1e-9 && (a[0].1 - b[0].1).abs() < 1e-9);
        }
    }

    #[test]
    fn letter_spacing_adds_room_between_letters_and_line_spacing_between_lines() {
        let plain = Text::new([0.0, 0.0], "HH", 10.0);
        let spaced = Text { letter_spacing: 20.0, ..plain.clone() };
        let (a, b) = (span(&plain), span(&spaced));
        assert!(((b.1 - b.0) - (a.1 - a.0) - 2.0).abs() < 1e-9, "20 % of 10 mm between the two letters: {a:?} {b:?}");
        let gap = |t: &Text| {
            let base: Vec<f64> = t.letters().iter().map(|l| l.baseline).collect();
            base[0] - base[1]
        };
        let two = Text::new([0.0, 0.0], "H\nH", 10.0);
        let wide = Text { line_spacing: 200.0, ..two.clone() };
        assert!((gap(&wide) - 2.0 * gap(&two)).abs() < 1e-9);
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
