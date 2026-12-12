//! The single-line fonts built into the program (#126): letters drawn as strokes, not as outlines,
//! for engraving along the line with a V-bit or a small cutter. A [`Text`](crate::Text) in one of
//! them is made of open paths only.
//!
//! They are SVG fonts, shipped unchanged in `assets/fonts/single-line` (credits and licences there
//! and in each file), and read on first use. A text names one by its family name, as it names an
//! installed font by its full name.
//!
//! WHY these two: each letter is one line drawn with Bézier curves. The Hershey and EMS fonts
//! tried first are straight pieces only, which show as corners on a round letter at any size worth
//! engraving, and some of them draw a thick stroke as two or three lines side by side.

use crate::Pt;
use std::collections::HashMap;
use std::sync::OnceLock;

/// The fonts, in the order they are offered: their files.
const FILES: [&str; 2] = [
    include_str!("../../../assets/fonts/single-line/ReliefSingleLineSVG-Regular.svg"),
    include_str!("../../../assets/fonts/single-line/TwinSans.svg"),
];

/// One step of a stroke, in the font's units (y up).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// A new stroke starts here.
    Move(Pt),
    Line(Pt),
    Cubic(Pt, Pt, Pt),
}

/// One letter: how far it moves the next one on, and its strokes.
#[derive(Clone, Debug, PartialEq)]
pub struct Glyph {
    pub advance: f64,
    pub steps: Vec<Step>,
}

/// A single-line font.
#[derive(Debug)]
pub struct SingleLine {
    /// Its family name, e.g. "Twin Sans": what a text stores.
    pub name: String,
    /// How tall a capital is (the top of its H), and the distance from line to line (font units).
    pub cap: f64,
    pub line: f64,
    glyphs: Vec<Glyph>,
    by_char: HashMap<char, usize>,
    /// How much further apart a pair of letters is set (below 0: closer), by their numbers.
    kerns: HashMap<(usize, usize), f64>,
}

impl SingleLine {
    /// The letter for `ch`, by its number.
    pub fn glyph_index(&self, ch: char) -> Option<usize> {
        self.by_char.get(&ch).copied()
    }

    pub fn glyph(&self, index: usize) -> &Glyph {
        &self.glyphs[index]
    }

    /// How much further apart the pair `left`, `right` is set (font units; below 0: closer).
    pub fn kerning(&self, left: usize, right: usize) -> f64 {
        self.kerns.get(&(left, right)).copied().unwrap_or(0.0)
    }

    /// The font in `svg`; `None` when it is no SVG font or has no name.
    fn read(svg: &str) -> Option<SingleLine> {
        // WHY a DTD allowed: the files begin with the SVG 1.1 doctype (they declare no entities)
        let doc = roxmltree::Document::parse_with_options(svg, roxmltree::ParsingOptions { allow_dtd: true, ..Default::default() }).ok()?;
        let font = doc.descendants().find(|n| n.has_tag_name("font"))?;
        let face = font.children().find(|n| n.has_tag_name("font-face"))?;
        let number = |n: roxmltree::Node, key: &str| n.attribute(key).and_then(|v| v.trim().parse::<f64>().ok());
        let default_advance = number(font, "horiz-adv-x").unwrap_or(0.0);
        let (mut glyphs, mut by_char, mut by_name) = (Vec::new(), HashMap::new(), HashMap::new());
        for g in font.children().filter(|n| n.has_tag_name("glyph")) {
            let mut chars = g.attribute("unicode").unwrap_or("").chars();
            // WHY one character only: a glyph for several (a ligature) or none (an alternate) is
            // never asked for
            let (Some(ch), None) = (chars.next(), chars.next()) else { continue };
            by_char.entry(ch).or_insert(glyphs.len());
            if let Some(name) = g.attribute("glyph-name") {
                by_name.insert(name, glyphs.len());
            }
            glyphs.push(Glyph { advance: number(g, "horiz-adv-x").unwrap_or(default_advance), steps: path(g.attribute("d").unwrap_or("")) });
        }
        let mut kerns = HashMap::new();
        for k in font.children().filter(|n| n.has_tag_name("hkern")) {
            // each side names its letters by glyph name (g1, g2) or by character (u1, u2)
            let side = |g: &str, u: &str| -> Vec<usize> {
                let names = k.attribute(g).into_iter().flat_map(|v| v.split(',')).filter_map(|n| by_name.get(n.trim()).copied());
                let chars = k.attribute(u).into_iter().flat_map(|v| v.split(',')).filter_map(|c| {
                    let mut c = c.trim().chars();
                    match (c.next(), c.next()) {
                        (Some(ch), None) => by_char.get(&ch).copied(),
                        _ => None,
                    }
                });
                names.chain(chars).collect()
            };
            // WHY the sign turned: an SVG font says by how much the pair moves closer
            let Some(closer) = number(k, "k") else { continue };
            for l in side("g1", "u1") {
                for r in side("g2", "u2") {
                    kerns.insert((l, r), -closer);
                }
            }
        }
        let units = number(face, "units-per-em").unwrap_or(1000.0);
        // WHY the top of the H, not the font's cap-height: a text is as high as its capitals, and an
        // SVG font need not say how high they are, or may say it wrong
        let top = |ch: char| -> Option<f64> {
            let g = &glyphs[*by_char.get(&ch)?];
            g.steps.iter().flat_map(|s| ends(s)).map(|p| p[1]).fold(None, |m: Option<f64>, y| Some(m.map_or(y, |m| m.max(y))))
        };
        let cap = top('H').or_else(|| top('I')).filter(|c| *c > 0.0).unwrap_or(units * 0.7);
        // WHY the depth below the line taken either way: one file gives it as -200, the other as 14
        let line = match (number(face, "ascent"), number(face, "descent")) {
            (Some(a), Some(d)) if a + d.abs() > 0.0 => a + d.abs(),
            _ => units,
        };
        let family = face.attribute("font-family")?.trim();
        // WHY " SVG" dropped: Relief SingleLine names its file format in its family name
        let name = family.strip_suffix(" SVG").unwrap_or(family).to_string();
        Some(SingleLine { name, cap, line, glyphs, by_char, kerns })
    }
}

/// The points a step ends at (and passes its handles through).
fn ends(s: &Step) -> Vec<Pt> {
    match *s {
        Step::Move(p) | Step::Line(p) => vec![p],
        Step::Cubic(a, b, c) => vec![a, b, c],
    }
}

/// The single-line fonts, in the order they are offered.
pub fn all() -> &'static [SingleLine] {
    static FONTS: OnceLock<Vec<SingleLine>> = OnceLock::new();
    FONTS.get_or_init(|| FILES.iter().filter_map(|svg| SingleLine::read(svg)).collect())
}

/// The single-line font named `name`.
pub fn find(name: &str) -> Option<&'static SingleLine> {
    if name.is_empty() {
        return None;
    }
    all().iter().find(|f| f.name == name)
}

/// The strokes of an SVG path `d`: moves, lines and cubics, all absolute; quadratics become cubics,
/// a closing Z a line back to where the stroke began.
pub fn path(d: &str) -> Vec<Step> {
    let mut words = Words { s: d.as_bytes(), at: 0 };
    let mut out = Vec::new();
    let (mut cur, mut start, mut last_handle): (Pt, Pt, Option<Pt>) = ([0.0, 0.0], [0.0, 0.0], None);
    let mut command = b'M';
    while let Some(c) = words.command_or_number() {
        if let Some(letter) = c {
            command = letter;
        }
        let rel = command.is_ascii_lowercase();
        let at = |p: Pt| if rel { [cur[0] + p[0], cur[1] + p[1]] } else { p };
        let point = |w: &mut Words| -> Option<Pt> { Some([w.number()?, w.number()?]) };
        let step = match command.to_ascii_uppercase() {
            b'M' => {
                let Some(p) = point(&mut words) else { break };
                let p = at(p);
                start = p;
                // WHY: numbers after a move's first pair are lines
                command = if rel { b'l' } else { b'L' };
                Some(Step::Move(p))
            }
            b'L' => point(&mut words).map(|p| Step::Line(at(p))),
            b'H' => words.number().map(|x| Step::Line([if rel { cur[0] + x } else { x }, cur[1]])),
            b'V' => words.number().map(|y| Step::Line([cur[0], if rel { cur[1] + y } else { y }])),
            b'C' => match (point(&mut words), point(&mut words), point(&mut words)) {
                (Some(a), Some(b), Some(c)) => Some(Step::Cubic(at(a), at(b), at(c))),
                _ => None,
            },
            b'S' => match (point(&mut words), point(&mut words)) {
                (Some(b), Some(c)) => {
                    let a = last_handle.map_or(cur, |h| [2.0 * cur[0] - h[0], 2.0 * cur[1] - h[1]]);
                    Some(Step::Cubic(a, at(b), at(c)))
                }
                _ => None,
            },
            b'Q' => match (point(&mut words), point(&mut words)) {
                (Some(q), Some(c)) => {
                    let (q, c) = (at(q), at(c));
                    // a quadratic is the cubic with its two inner points 2/3 of the way to its handle
                    let third = |from: Pt| [from[0] + 2.0 / 3.0 * (q[0] - from[0]), from[1] + 2.0 / 3.0 * (q[1] - from[1])];
                    Some(Step::Cubic(third(cur), third(c), c))
                }
                _ => None,
            },
            b'Z' => Some(Step::Line(start)),
            // anything else (an arc) is not in these fonts: the rest is left out
            _ => None,
        };
        let Some(step) = step else { break };
        last_handle = if let Step::Cubic(_, b, _) = step { Some(b) } else { None };
        cur = *ends(&step).last().expect("a step ends somewhere");
        out.push(step);
    }
    out
}

/// The commands and numbers of a path, one after the other.
struct Words<'a> {
    s: &'a [u8],
    at: usize,
}

impl Words<'_> {
    fn skip(&mut self) {
        while self.at < self.s.len() && (self.s[self.at].is_ascii_whitespace() || self.s[self.at] == b',') {
            self.at += 1;
        }
    }

    /// The next command letter (`Some(Some(..))`), or a number following (`Some(None)`, left to be
    /// read), or the end.
    fn command_or_number(&mut self) -> Option<Option<u8>> {
        self.skip();
        let c = *self.s.get(self.at)?;
        if c.is_ascii_alphabetic() && c != b'e' && c != b'E' {
            self.at += 1;
            return Some(Some(c));
        }
        (c.is_ascii_digit() || matches!(c, b'-' | b'+' | b'.')).then_some(None)
    }

    fn number(&mut self) -> Option<f64> {
        self.skip();
        let from = self.at;
        let s = self.s;
        let mut i = self.at;
        if i < s.len() && matches!(s[i], b'-' | b'+') {
            i += 1;
        }
        let mut dot = false;
        while i < s.len() && (s[i].is_ascii_digit() || (s[i] == b'.' && !dot)) {
            dot |= s[i] == b'.';
            i += 1;
        }
        if i < s.len() && matches!(s[i], b'e' | b'E') {
            let mut j = i + 1;
            if j < s.len() && matches!(s[j], b'-' | b'+') {
                j += 1;
            }
            if j < s.len() && s[j].is_ascii_digit() {
                i = j;
                while i < s.len() && s[i].is_ascii_digit() {
                    i += 1;
                }
            }
        }
        let n = std::str::from_utf8(&s[from..i]).ok()?.parse().ok()?;
        self.at = i;
        Some(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_font_is_read_with_its_letters_and_umlauts() {
        let names: Vec<&str> = all().iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["Relief SingleLine", "Twin Sans"]);
        for f in all() {
            for ch in ('A'..='Z').chain('a'..='z').chain('0'..='9').chain("äöüÄÖÜß".chars()) {
                let g = f.glyph_index(ch).unwrap_or_else(|| panic!("{} has {ch}", f.name));
                assert!(!f.glyph(g).steps.is_empty() && f.glyph(g).advance > 0.0, "{} draws {ch}", f.name);
            }
            // capitals about two thirds of the line, as in any font
            assert!(f.cap / f.line > 0.6 && f.cap / f.line < 0.75, "{}: {} {}", f.name, f.cap, f.line);
        }
        assert_eq!((find("Relief SingleLine").unwrap().cap, find("Relief SingleLine").unwrap().line), (680.0, 1000.0));
        assert_eq!((find("Twin Sans").unwrap().cap, find("Twin Sans").unwrap().line), (42.0, 64.0), "a depth given as a positive number counts as well");
        assert!(find("").is_none() && find("Arial").is_none());
    }

    #[test]
    fn a_round_letter_is_one_line_of_curves() {
        for f in all() {
            for ch in "oOe08l".chars() {
                let steps = &f.glyph(f.glyph_index(ch).unwrap()).steps;
                let strokes = steps.iter().filter(|s| matches!(s, Step::Move(_))).count();
                assert_eq!(strokes, 1, "{}: {ch} is drawn as one line, not as two side by side", f.name);
                if ch != 'l' {
                    assert!(steps.iter().any(|s| matches!(s, Step::Cubic(..))), "{}: {ch} is curved, not made of corners", f.name);
                }
            }
        }
    }

    #[test]
    fn a_font_that_brings_kerning_has_it_by_glyph_name() {
        let relief = find("Relief SingleLine").unwrap();
        let g = |ch| relief.glyph_index(ch).unwrap();
        assert!(relief.kerning(g('A'), g('V')) < 0.0, "A and V move closer");
        assert!(relief.kerning(g('Ä'), g('T')) < 0.0, "so do the A's with accents, named in the same group");
        assert_eq!(relief.kerning(g('H'), g('H')), 0.0);
        let twin = find("Twin Sans").unwrap();
        assert_eq!(twin.kerning(twin.glyph_index('A').unwrap(), twin.glyph_index('V').unwrap()), 0.0, "Twin Sans has none");
    }

    #[test]
    fn a_path_is_read_with_relative_steps_curves_and_numbers_in_any_form() {
        let steps = path("M 1 2 L 3e1 4 l 1,1 H 0 v -2 C 1 1 2 2 3 3 Q 4 4 5 5 z m1-1 2 2");
        assert_eq!(steps[0], Step::Move([1.0, 2.0]));
        assert_eq!(steps[1], Step::Line([30.0, 4.0]));
        assert_eq!(steps[2], Step::Line([31.0, 5.0]));
        assert_eq!(steps[3], Step::Line([0.0, 5.0]));
        assert_eq!(steps[4], Step::Line([0.0, 3.0]));
        assert_eq!(steps[5], Step::Cubic([1.0, 1.0], [2.0, 2.0], [3.0, 3.0]));
        assert!(matches!(steps[6], Step::Cubic(_, _, [5.0, 5.0])));
        assert_eq!(steps[7], Step::Line([1.0, 2.0]), "Z goes back to where the stroke began");
        assert_eq!(steps[8], Step::Move([2.0, 1.0]));
        assert_eq!(steps[9], Step::Line([4.0, 3.0]), "pairs after a move are lines");
    }
}
