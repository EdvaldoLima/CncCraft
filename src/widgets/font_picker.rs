//! The font field of a text: a button with the chosen font's name, and below it a list of every font
//! on this computer to choose from — searchable, each row showing the text itself set in that font.
//! The built-in fonts come first: the one for outlines, then the single-line fonts for engraving.
//!
//! The previews are drawn from the very letter outlines the drawing and the toolpaths use
//! (`shape_edit::forms::text_preview`), filled and anti-aliased into a small picture. That happens in
//! a background thread, so scrolling through hundreds of fonts never holds the program up; a row
//! shows its picture as soon as it is ready.

use crate::theme::{ink, muted};
use egui::{ColorImage, Rect, Sense, TextureHandle, TextureOptions, Vec2};
use shape_edit::{fonts, Contour};
use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver, Sender};
use crate::app::tooltip::{Tip, WithTip};

/// Height of one row of the list (points).
const ROW_H: f32 = 50.0;
/// Height of the preview picture in a row, and its widest (points).
const PREVIEW_H: f32 = 28.0;
const PREVIEW_W: f32 = 320.0;
/// How many previews are kept at most; the ones not looked at for longest go first.
const KEEP: usize = 240;
/// How much of the text a preview shows.
const SAMPLE_CHARS: usize = 24;
/// The preview's vertical frame around the letters (capital height 1, baseline at −0.5): room for
/// descenders below and ascenders and accents above.
const FRAME: (f64, f64) = (-0.85, 0.78);

/// A preview: still being drawn, drawn, or nothing to show (no outline in that font).
enum Preview {
    Waiting,
    Ready(TextureHandle),
    Empty,
}

/// A preview to draw: the font, the text, the picture's size in pixels.
struct Job {
    font: String,
    sample: String,
    size: [usize; 2],
}

/// A drawn preview.
struct Done {
    font: String,
    sample: String,
    image: Option<ColorImage>,
}

/// A row of the list: the built-in font, a built-in single-line font, an installed family.
#[derive(Clone, Copy)]
enum Row {
    BuiltIn,
    SingleLine(&'static shape_edit::single_line::SingleLine),
    Family(&'static fonts::Family),
}

/// How thick a single-line font's strokes are drawn in its preview, as a share of the capital height.
const STROKE: f64 = 0.07;

/// The font picker's state: the search words, the previews drawn so far and the thread drawing them.
#[derive(Default)]
pub struct FontPicker {
    search: String,
    /// by (font, sample text): the preview and the frame it was last shown in
    previews: HashMap<(String, String), (Preview, u64)>,
    /// the pixels per point the previews were drawn for — drawn again when it changes
    ppp: f32,
    worker: Option<(Sender<Job>, Receiver<Done>)>,
}

impl FontPicker {
    /// The font field for a text reading `text`, set in `font` (its full name, empty for the
    /// built-in font): the family — chosen from a list with previews — and below it the style
    /// (regular, bold, italic …). Returns whether the font was changed.
    pub fn show(&mut self, ui: &mut egui::Ui, font: &mut String, text: &str) -> bool {
        self.collect(ui.ctx());
        let before = font.clone();
        let current = fonts::find(font);
        let family = current.and_then(|f| fonts::family_of(&f.name));
        let single = shape_edit::single_line::find(font);
        // WHY the name alone: whether a font comes with the program or from the computer is all one
        // to whoever picks it
        let built_in = fonts::BUILT_IN.to_string();
        let shown = match (family, single) {
            (Some(fam), _) => fam.name.clone(),
            (None, Some(s)) => s.name.clone(),
            (None, None) if font.is_empty() => built_in.clone(),
            (None, None) => font.clone(),
        };
        let popup = ui.make_persistent_id("font_picker");
        // the width there is: a long family name is shortened, not widening the panel
        let button = combo_button(ui, &shown).tip(&Tip::new(t!("Schrift"), t!("Schrift wählen – jede Schrift zeigt deinen Text als Vorschau")));
        if button.clicked() {
            ui.memory_mut(|m| m.toggle_popup(popup));
            self.search.clear();
        }
        let sample = sample_of(text);
        // the text keeps its weight and slant when it moves to another family, as far as there is one
        let (weight, italic) = current.map_or((400, false), |f| (f.weight, f.italic));
        egui::popup_below_widget(ui, popup, &button, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
            ui.set_width(PREVIEW_W + 40.0);
            let search = ui.add(egui::TextEdit::singleline(&mut self.search).hint_text(t!("Schrift suchen …")).desired_width(f32::INFINITY));
            if button.clicked() {
                search.request_focus();
            }
            ui.add_space(4.0);
            let words = self.search.to_lowercase();
            // (the name shown, the face its preview is set in, the row) — the built-in fonts first
            let mut rows: Vec<(String, String, Row)> = Vec::new();
            if words.is_empty() || built_in.to_lowercase().contains(&words) {
                rows.push((built_in.clone(), String::new(), Row::BuiltIn));
            }
            // WHY "single-line" searchable too: it is how they are found among hundreds of fonts
            let kind = t!("Einstrich, zum Gravieren");
            for f in shape_edit::single_line::all() {
                let label = format!("{} · {kind}", f.name);
                if words.is_empty() || label.to_lowercase().contains(&words) {
                    rows.push((label, f.name.clone(), Row::SingleLine(f)));
                }
            }
            rows.extend(fonts::families().iter().filter(|f| words.is_empty() || f.name.to_lowercase().contains(&words)).map(|f| (f.name.clone(), f.regular().name.clone(), Row::Family(f))));
            if rows.is_empty() {
                ui.label(egui::RichText::new(t!("Keine passende Schrift")).color(muted()));
                return;
            }
            // WHY a least height for the list: egui lays a popup out in the size it had the time
            // before, so after a search that found two fonts the list would stay two rows tall
            egui::ScrollArea::vertical().max_height(ROW_H * 8.0).min_scrolled_height(ROW_H * 8.0).auto_shrink([false, true]).show_rows(ui, ROW_H, rows.len(), |ui, range| {
                for (label, face, row) in &rows[range] {
                    let chosen = match row {
                        Row::Family(fam) => family.is_some_and(|f| f.name == fam.name),
                        Row::SingleLine(s) => *font == s.name,
                        Row::BuiltIn => font.is_empty(),
                    };
                    let sample = if sample.is_empty() { label.as_str() } else { sample.as_str() };
                    if self.row(ui, face, label, sample, chosen) {
                        *font = match row {
                            Row::Family(fam) => fam.closest(weight, italic).name.clone(),
                            Row::SingleLine(s) => s.name.clone(),
                            Row::BuiltIn => String::new(),
                        };
                        ui.memory_mut(|m| m.close_popup());
                    }
                }
            });
        });
        // the style of the family (Regular, Bold …) under a label of its own, as every field has
        crate::props::label(ui, &t!("Stil"));
        if let Some(fam) = family {
            style_row(ui, font, fam);
        } else if font.is_empty() || single.is_some() {
            // the built-in fonts have one style only: the switches show, greyed out, and say why
            ui.horizontal(|ui| {
                let why = t!("Diese Schrift hat nur einen Schnitt – für Fett und Kursiv eine andere Schrift wählen");
                ui.add_enabled(false, egui::SelectableLabel::new(false, egui::RichText::new(t!("F")).strong())).tip(&Tip::new(t!("Fett"), "").when_disabled(why.clone()));
                ui.add_enabled(false, egui::SelectableLabel::new(false, egui::RichText::new(t!("K")).italics())).tip(&Tip::new(t!("Kursiv"), "").when_disabled(why.clone()));
            });
        } else {
            ui.label(egui::RichText::new(t!("Hier nicht verfügbar – gezeigt in %{name}", name = fonts::BUILT_IN)).small().color(crate::theme::error()));
        }
        *font != before
    }

    /// One row: the font's name, and the sample set in it. Returns whether it was clicked.
    fn row(&mut self, ui: &mut egui::Ui, font: &str, label: &str, sample: &str, chosen: bool) -> bool {
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW_H), Sense::click());
        let painter = ui.painter_at(rect);
        let visuals = ui.visuals();
        if chosen {
            painter.rect_filled(rect, 4.0, visuals.selection.bg_fill.gamma_multiply(0.5));
        } else if resp.hovered() {
            painter.rect_filled(rect, 4.0, visuals.widgets.hovered.weak_bg_fill);
        }
        painter.text(rect.left_top() + Vec2::new(8.0, 4.0), egui::Align2::LEFT_TOP, label, egui::FontId::proportional(11.0), muted());
        let at = Rect::from_min_size(rect.left_top() + Vec2::new(8.0, 18.0), Vec2::new(PREVIEW_W, PREVIEW_H));
        match self.preview(ui.ctx(), font, sample) {
            Some(tex) => {
                let size = tex.size_vec2() / ui.ctx().pixels_per_point();
                let shown = Rect::from_min_size(at.min, Vec2::new(size.x.min(at.width()), size.y));
                let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(shown.width() / size.x, 1.0));
                painter.image(tex.id(), shown, uv, ink());
            }
            None => {
                painter.text(at.left_center(), egui::Align2::LEFT_CENTER, "…", egui::FontId::proportional(14.0), muted());
            }
        }
        resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
    }

    /// The preview of `sample` in `font`, if drawn yet; asks the thread for it otherwise.
    fn preview(&mut self, ctx: &egui::Context, font: &str, sample: &str) -> Option<TextureHandle> {
        let frame = ctx.cumulative_pass_nr();
        let key = (font.to_string(), sample.to_string());
        if let Some((p, seen)) = self.previews.get_mut(&key) {
            *seen = frame;
            return match p {
                Preview::Ready(t) => Some(t.clone()),
                _ => None,
            };
        }
        let ppp = ctx.pixels_per_point();
        let size = [(PREVIEW_W * ppp) as usize, (PREVIEW_H * ppp) as usize];
        let jobs = &self.worker.get_or_insert_with(|| spawn(ctx.clone())).0;
        if jobs.send(Job { font: key.0.clone(), sample: key.1.clone(), size }).is_ok() {
            self.previews.insert(key, (Preview::Waiting, frame));
        }
        None
    }

    /// Take in what the thread has drawn; forget previews drawn for another screen scale, and the
    /// ones not looked at for longest once there are too many.
    fn collect(&mut self, ctx: &egui::Context) {
        if self.ppp != ctx.pixels_per_point() {
            self.ppp = ctx.pixels_per_point();
            self.previews.retain(|_, (p, _)| matches!(p, Preview::Waiting));
        }
        if let Some((_, done)) = &self.worker {
            while let Ok(d) = done.try_recv() {
                let p = match d.image {
                    Some(img) => Preview::Ready(ctx.load_texture(format!("font-preview {}", d.font), img, TextureOptions::LINEAR)),
                    None => Preview::Empty,
                };
                let seen = self.previews.get(&(d.font.clone(), d.sample.clone())).map_or(0, |(_, s)| *s);
                self.previews.insert((d.font, d.sample), (p, seen));
            }
        }
        if self.previews.len() > KEEP {
            let mut by_age: Vec<((String, String), u64)> = self.previews.iter().filter(|(_, (p, _))| !matches!(p, Preview::Waiting)).map(|(k, (_, s))| (k.clone(), *s)).collect();
            by_age.sort_by_key(|(_, s)| *s);
            for (k, _) in by_age.into_iter().take(self.previews.len() - KEEP) {
                self.previews.remove(&k);
            }
        }
    }
}

/// The style of the family `fam` the text is set in: a list of all its styles, and the two usual
/// switches, bold and italic — each greyed out when the family has no such face.
fn style_row(ui: &mut egui::Ui, font: &mut String, fam: &'static fonts::Family) {
    let Some(me) = fonts::find(font) else { return };
    ui.horizontal(|ui| {
        // the width there is, less the room of the two switches beside it
        let width = ui.available_width() - 2.0 * (ui.spacing().interact_size.y + ui.spacing().item_spacing.x) - ui.spacing().button_padding.x * 2.0;
        egui::ComboBox::from_id_salt("font_style").width(width.max(60.0)).selected_text(&me.style).show_ui(ui, |ui| {
            for f in &fam.faces {
                if ui.selectable_label(f.name == me.name, &f.style).clicked() {
                    *font = f.name.clone();
                }
            }
        });
        let switch = |ui: &mut egui::Ui, on: bool, other: Option<&'static str>, glyph: egui::RichText, tip: String, none: String| {
            let r = ui.add_enabled(other.is_some(), egui::SelectableLabel::new(on, glyph)).tip(&Tip::new(tip, "").when_disabled(none));
            r.clicked().then_some(other).flatten()
        };
        let bold = fonts::with_bold(&me.name, !me.is_bold());
        let italic = fonts::with_italic(&me.name, !me.italic);
        let to_bold = switch(ui, me.is_bold(), bold, egui::RichText::new(t!("F")).strong(), t!("Fett"), t!("Diese Schrift hat keinen fetten Schnitt"));
        let to_italic = switch(ui, me.italic, italic, egui::RichText::new(t!("K")).italics(), t!("Kursiv"), t!("Diese Schrift hat keinen kursiven Schnitt"));
        if let Some(name) = to_bold.or(to_italic) {
            *font = name.to_string();
        }
    });
}

/// The first line of the text, shortened: what a preview shows.
fn sample_of(text: &str) -> String {
    let line = text.lines().next().unwrap_or("").trim();
    let mut s: String = line.chars().take(SAMPLE_CHARS).collect();
    if line.chars().count() > SAMPLE_CHARS {
        s.push('…');
    }
    s
}

/// The thread that draws the previews, one after the other, and wakes the window for each.
fn spawn(ctx: egui::Context) -> (Sender<Job>, Receiver<Done>) {
    let (jobs, inbox) = channel::<Job>();
    let (outbox, done) = channel::<Done>();
    std::thread::Builder::new()
        .name("font previews".into())
        .spawn(move || {
            while let Ok(job) = inbox.recv() {
                let letters = shape_edit::forms::text_preview(&job.font, &job.sample, 1.0);
                let image = rasterize(&letters, job.size);
                if outbox.send(Done { font: job.font, sample: job.sample, image }).is_err() {
                    break;
                }
                ctx.request_repaint();
            }
        })
        .expect("the preview thread starts");
    (jobs, done)
}

/// Fill the letter outlines (capital height 1) into a white picture whose alpha is the coverage, at
/// most `size` pixels: the outlines filled by the nonzero rule (as fonts are), a single-line font's
/// open strokes drawn [`STROKE`] thick, smoothed with four samples per pixel row and exact coverage
/// across. `None` when there is nothing to draw.
fn rasterize(letters: &[Contour], size: [usize; 2]) -> Option<ColorImage> {
    let (lo, hi) = shape_edit::geometry::bounds_of(letters)?;
    // WHY each piece of a stroke as a thin box of its own, a little longer than the piece: filled
    // like an outline, the boxes overlap where the pieces meet, so a stroke shows without gaps
    let boxes: Vec<Contour> = letters.iter().filter(|c| !c.closed).flat_map(|c| c.pts.windows(2).filter_map(|w| stroke_box(w[0], w[1], STROKE / 2.0))).collect();
    let letters: Vec<&Contour> = letters.iter().filter(|c| c.closed).chain(&boxes).collect();
    let h = size[1].max(1);
    let s = h as f64 / (FRAME.1 - FRAME.0);
    let w = (((hi[0] - lo[0]) * s).ceil() as usize + 2).clamp(1, size[0].max(1));
    let edges: Vec<(shape_edit::Pt, shape_edit::Pt)> = letters
        .iter()
        .flat_map(|c| {
            let n = c.pts.len();
            (0..n).map(move |i| (c.pts[i], c.pts[(i + 1) % n]))
        })
        .collect();
    let mut alpha = vec![0f32; w * h];
    const SUB: usize = 4;
    let mut hits: Vec<(f64, i32)> = Vec::new();
    for py in 0..h {
        let row = &mut alpha[py * w..(py + 1) * w];
        for sub in 0..SUB {
            let y = FRAME.1 - (py as f64 + (sub as f64 + 0.5) / SUB as f64) / s;
            hits.clear();
            for &(a, b) in &edges {
                if (a[1] <= y) != (b[1] <= y) {
                    let x = a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
                    hits.push(((x - lo[0]) * s + 1.0, if b[1] > a[1] { 1 } else { -1 }));
                }
            }
            hits.sort_by(|p, q| p.0.total_cmp(&q.0));
            let mut winding = 0;
            for k in 0..hits.len() {
                winding += hits[k].1;
                if winding != 0 && k + 1 < hits.len() {
                    cover(row, hits[k].0, hits[k + 1].0, 1.0 / SUB as f32);
                }
            }
        }
    }
    let rgba: Vec<u8> = alpha.iter().flat_map(|a| [255, 255, 255, (a.clamp(0.0, 1.0) * 255.0).round() as u8]).collect();
    Some(ColorImage::from_rgba_unmultiplied([w, h], &rgba))
}

/// The piece of a stroke from `a` to `b`, `half` to either side and beyond either end, as an outline
/// turning anticlockwise (all such boxes add up where they overlap); `None` for a piece of no length.
fn stroke_box(a: shape_edit::Pt, b: shape_edit::Pt, half: f64) -> Option<Contour> {
    let len = (b[0] - a[0]).hypot(b[1] - a[1]);
    if len < 1e-12 {
        // a dot (as an i's, in some fonts) is a square
        return Some(Contour::closed(vec![[a[0] - half, a[1] - half], [a[0] + half, a[1] - half], [a[0] + half, a[1] + half], [a[0] - half, a[1] + half]]));
    }
    let d = [(b[0] - a[0]) / len * half, (b[1] - a[1]) / len * half];
    let n = [-d[1], d[0]];
    let (a, b) = ([a[0] - d[0], a[1] - d[1]], [b[0] + d[0], b[1] + d[1]]);
    Some(Contour::closed(vec![[a[0] - n[0], a[1] - n[1]], [b[0] - n[0], b[1] - n[1]], [b[0] + n[0], b[1] + n[1]], [a[0] + n[0], a[1] + n[1]]]))
}

/// Add `weight` × how much of each pixel the span `x0..x1` covers to `row`.
fn cover(row: &mut [f32], x0: f64, x1: f64, weight: f32) {
    let (x0, x1) = (x0.max(0.0), x1.min(row.len() as f64));
    if x1 <= x0 {
        return;
    }
    for i in x0.floor() as usize..(x1.ceil() as usize).min(row.len()) {
        let part = (x1.min(i as f64 + 1.0) - x0.max(i as f64)).max(0.0);
        row[i] += part as f32 * weight;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_letter_is_filled_and_its_hole_left_open() {
        // a square "O": outer ring 0..1, hole 0.3..0.7 the other way round (as fonts draw holes)
        let outer = Contour::closed(vec![[0.0, -0.5], [1.0, -0.5], [1.0, 0.5], [0.0, 0.5]]);
        let hole = Contour::closed(vec![[0.3, -0.2], [0.3, 0.2], [0.7, 0.2], [0.7, -0.2]]);
        let img = rasterize(&[outer, hole], [400, 100]).expect("something to draw");
        let [w, h] = img.size;
        let a = |x: f64, y: f64| img.pixels[(((FRAME.1 - y) / (FRAME.1 - FRAME.0) * h as f64) as usize) * w + (x * (h as f64 / (FRAME.1 - FRAME.0)) + 1.0) as usize].a();
        assert!(a(0.15, 0.0) > 250, "the ring is filled");
        assert!(a(0.5, 0.0) < 5, "the hole stays open");
        assert!(a(0.5, 0.65) < 5, "nothing above the letter");
    }

    #[test]
    fn a_single_line_font_shows_its_strokes() {
        let strokes = shape_edit::forms::text_preview("Twin Sans", "O", 1.0);
        assert!(!strokes.is_empty() && strokes.iter().all(|c| !c.closed));
        let img = rasterize(&strokes, [400, 100]).expect("something to draw");
        assert!(img.pixels.iter().filter(|p| p.a() > 200).count() > 50, "the strokes are drawn, not left out");
        // the inside of the O stays empty
        let [w, h] = img.size;
        let (lo, hi) = shape_edit::geometry::bounds_of(&strokes).unwrap();
        let s = h as f64 / (FRAME.1 - FRAME.0);
        let (cx, cy) = ((lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0);
        let at = img.pixels[((FRAME.1 - cy) * s) as usize * w + ((cx - lo[0]) * s + 1.0) as usize].a();
        assert!(at < 5, "the O is not filled: {at}");
    }

    #[test]
    fn the_list_is_as_tall_as_ever_after_a_search_that_found_little() {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx, true);
        let mut picker = FontPicker::default();
        let mut font = String::new();
        // the popup opened under the font field; its height after each frame
        let mut frame = |picker: &mut FontPicker| {
            let mut popup = egui::Id::NULL;
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 900.0))), ..Default::default() };
            let _ = ctx.run(input, |ctx| {
                egui::SidePanel::left("panel").show(ctx, |ui| {
                    popup = ui.make_persistent_id("font_picker");
                    ui.memory_mut(|m| m.open_popup(popup));
                    picker.show(ui, &mut font, "Text");
                });
            });
            ctx.memory(|m| m.area_rect(popup)).map_or(0.0, |r| r.height())
        };
        for _ in 0..3 {
            frame(&mut picker);
        }
        // (as many rows as there are fonts, up to eight: the built-in ones at least)
        let full = frame(&mut picker);
        picker.search = shape_edit::single_line::all()[0].name.clone();
        for _ in 0..3 {
            frame(&mut picker);
        }
        let found = frame(&mut picker);
        assert!(found < full - ROW_H, "one font found: the list as short as that, {found} of {full}");
        picker.search.clear();
        for _ in 0..3 {
            frame(&mut picker);
        }
        assert_eq!(frame(&mut picker), full, "every font again, in a list as tall as before");
    }

    #[test]
    fn the_sample_is_the_first_line_shortened() {
        assert_eq!(sample_of("CncCraft\nzweite Zeile"), "CncCraft");
        assert_eq!(sample_of(&"x".repeat(30)), format!("{}…", "x".repeat(SAMPLE_CHARS)));
        assert_eq!(sample_of(""), "");
    }

    #[test]
    fn nothing_to_draw_gives_no_picture() {
        assert!(rasterize(&[], [100, 20]).is_none());
    }
}

/// A field that opens a list, drawn as egui's combo box is: the text on the left, the arrow on the
/// right, the width there is (a long text is cut, not widening the panel).
// WHY not a ComboBox: the list is a popup of its own (search, previews), a Button centres its text
fn combo_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let height = ui.spacing().interact_size.y.max(24.0);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), height), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let look = ui.style().interact(&resp);
        let pad = ui.spacing().button_padding.x;
        let icon = ui.spacing().icon_width;
        ui.painter().rect(rect.expand(look.expansion), look.rounding, look.weak_bg_fill, look.bg_stroke);
        let galley = egui::WidgetText::from(egui::RichText::new(text).color(ink())).into_galley(ui, Some(egui::TextWrapMode::Truncate), rect.width() - 3.0 * pad - icon, egui::TextStyle::Button);
        ui.painter().galley(egui::pos2(rect.left() + pad, rect.center().y - galley.size().y / 2.0), galley, ink());
        // the arrow, as egui draws it in a combo box
        let mid = egui::pos2(rect.right() - pad - icon / 2.0, rect.center().y);
        let (w, h) = (icon * 0.5, icon * 0.3);
        let points = vec![mid + egui::vec2(-w / 2.0, -h / 2.0), mid + egui::vec2(w / 2.0, -h / 2.0), mid + egui::vec2(0.0, h / 2.0)];
        ui.painter().add(egui::Shape::convex_polygon(points, look.fg_stroke.color, egui::Stroke::NONE));
    }
    resp
}
