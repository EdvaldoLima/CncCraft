//! The properties panel: editable fields for one selected shape, one block per shape class.

use crate::theme::ink;
use crate::widgets::FontPicker;
use crate::app::tooltip::{Tip, WithTip};
use shape_edit::{Circle, Compound, Dim, Ellipse, Path, Polygon, Pt, Rect, Shape, Slot, Text};

/// The sizes of the shape as typed (a number, a formula, variables), for fields that behave like
/// the size fields in the drawing; what is typed into them is collected in `taken` (#40).
pub struct Sizes<'a> {
    pub texts: Vec<(Dim, String)>,
    pub check: &'a dyn Fn(&str) -> Result<f64, String>,
    pub taken: Vec<(Dim, String)>,
    /// The middle along x and y as typed, where the shape's middle is the middle of its bounds
    /// (a typed middle is a distance from the plate's edge to it); what is typed is in `centre_taken`.
    pub centre: Option<[String; 2]>,
    pub centre_taken: Vec<(bool, String)>,
    pub id: egui::Id,
}

/// The field of size `dim`, `mm` long; `plain` draws a number field where the shape has no such
/// size to type.
fn size(ui: &mut egui::Ui, label: &str, sizes: &mut Sizes, dim: Dim, mm: f64, plain: impl FnOnce(&mut egui::Ui)) {
    row(ui, label, |ui| match sizes.texts.iter().find(|(d, _)| *d == dim) {
        Some((_, typed)) => {
            let id = sizes.id.with(("size", dim as u8));
            if let Some(text) = crate::widgets::formula_field::show(ui, id, typed, mm, sizes.check) {
                sizes.taken.push((dim, text));
            }
        }
        None => plain(ui),
    });
}

/// The heading of the first group of the panel.
pub fn heading(ui: &mut egui::Ui, title: &str) {
    ui.label(egui::RichText::new(title).strong().color(ink()));
}

/// A further group of the panel (a plugin's values, the envelope, the import): set apart from the
/// one above by a line, with its heading.
pub fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(10.0);
    ui.separator();
    ui.add_space(6.0);
    heading(ui, title);
}

/// A length field from `min` to `max` mm, in the document's unit.
fn mm(v: &mut f64, min: f64, max: f64) -> egui::DragValue<'_> {
    crate::widgets::unit_field::length(v, min, max)
}

/// The room between one field of the panel and the next one's label.
pub const FIELD_GAP: f32 = 10.0;

/// The label of a field, over it: small room above, cut at the panel's edge.
pub fn label(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add_space(FIELD_GAP);
    ui.add(egui::Label::new(egui::RichText::new(text).color(crate::theme::muted())).truncate())
}

// WHY label over field: the fields line up in the panel's full width whatever their labels say
fn row(ui: &mut egui::Ui, text: &str, add: impl FnOnce(&mut egui::Ui)) {
    label(ui, text);
    ui.scope(|ui| {
        // a value field takes the whole width
        ui.spacing_mut().interact_size.x = ui.available_width();
        add(ui);
    });
}

fn center(ui: &mut egui::Ui, c: &mut Pt, sizes: Option<&mut Sizes>) {
    let Some(sizes) = sizes.filter(|s| s.centre.is_some()) else {
        row(ui, &t!("Mitte X"), |ui| {
            ui.add(mm(&mut c[0], -1.0e6, 1.0e6));
        });
        row(ui, &t!("Mitte Y"), |ui| {
            ui.add(mm(&mut c[1], -1.0e6, 1.0e6));
        });
        return;
    };
    for (k, label) in [(0, t!("Mitte X")), (1, t!("Mitte Y"))] {
        let typed = sizes.centre.as_ref().map(|t| t[k].clone()).unwrap_or_default();
        let id = sizes.id.with(("centre", k));
        row(ui, &label, |ui| {
            if let Some(text) = crate::widgets::formula_field::show(ui, id, &typed, c[k], sizes.check) {
                sizes.centre_taken.push((k == 0, text));
            }
        });
    }
}

/// A length shown as twice its value (a diameter or width for a stored radius).
fn doubled(ui: &mut egui::Ui, label: &str, sizes: &mut Sizes, dim: Dim, half: &mut f64) {
    let mut full = *half * 2.0;
    size(ui, label, sizes, dim, full, |ui| {
        if ui.add(mm(&mut full, 0.1, 10000.0)).changed() {
            *half = full / 2.0;
        }
    });
}

fn rect(ui: &mut egui::Ui, r: &mut Rect, sizes: &mut Sizes) {
    center(ui, &mut r.center, Some(sizes));
    let (w, h) = (r.width, r.height);
    size(ui, &t!("Breite"), sizes, Dim::Width, w, |ui| {
        ui.add(mm(&mut r.width, 0.1, 10000.0));
    });
    size(ui, &t!("Höhe"), sizes, Dim::Height, h, |ui| {
        ui.add(mm(&mut r.height, 0.1, 10000.0));
    });
    row(ui, &t!("Eckradius"), |ui| {
        ui.add(mm(&mut r.corner_radius, 0.0, 1000.0));
    });
}

fn circle(ui: &mut egui::Ui, c: &mut Circle, sizes: &mut Sizes) {
    center(ui, &mut c.center, Some(sizes));
    doubled(ui, &t!("Durchmesser"), sizes, Dim::Diameter, &mut c.radius);
}

fn arc(ui: &mut egui::Ui, a: &mut shape_edit::Arc, sizes: &mut Sizes) {
    center(ui, &mut a.center, None);
    let r = a.radius;
    size(ui, &t!("Radius"), sizes, Dim::Radius, r, |ui| {
        ui.add(mm(&mut a.radius, 0.1, 10000.0));
    });
    // the two angles that bound the segment, shown and edited in degrees
    for (label, angle) in [(t!("Startwinkel"), &mut a.start), (t!("Endwinkel"), &mut a.end)] {
        let mut d = angle.to_degrees();
        row(ui, &label, |ui| {
            if ui.add(egui::DragValue::new(&mut d).speed(1.0).max_decimals(1).suffix(" °")).changed() {
                *angle = d.to_radians();
            }
        });
    }
}

fn ellipse(ui: &mut egui::Ui, e: &mut Ellipse, sizes: &mut Sizes) {
    center(ui, &mut e.center, Some(sizes));
    doubled(ui, &t!("Breite"), sizes, Dim::Width, &mut e.rx);
    doubled(ui, &t!("Höhe"), sizes, Dim::Height, &mut e.ry);
}

fn polygon(ui: &mut egui::Ui, p: &mut Polygon, sizes: &mut Sizes) {
    center(ui, &mut p.center, None);
    let r = p.radius;
    size(ui, &t!("Radius"), sizes, Dim::Radius, r, |ui| {
        ui.add(mm(&mut p.radius, 0.1, 10000.0));
    });
    row(ui, &t!("Ecken"), |ui| {
        // at least 3 sides: fewer is no polygon
        ui.add(egui::DragValue::new(&mut p.sides).range(3..=1000));
    });
}

fn text(ui: &mut egui::Ui, t: &mut Text, fonts: &mut FontPicker, sizes: &mut Sizes) {
    center(ui, &mut t.center, None);
    row(ui, &t!("Text"), |ui| {
        ui.add(egui::TextEdit::multiline(&mut t.text).desired_rows(2).desired_width(f32::INFINITY));
    });
    row(ui, &t!("Schrift"), |ui| {
        fonts.show(ui, &mut t.font, &t.text);
    });
    let h = t.height;
    size(ui, &t!("Höhe"), sizes, Dim::TextHeight, h, |ui| {
        ui.add(mm(&mut t.height, 1.0, 2000.0));
    });
    // how the letters are set (#116)
    row(ui, &t!("Zeichenabstand"), |ui| {
        ui.add(crate::widgets::Spinner::new(&mut t.letter_spacing, -50.0..=200.0, 1.0).max_decimals(1).suffix(" %")).tip(&Tip::new(t!("Zeichenabstand"), t!("Zusätzlicher Abstand zwischen den Buchstaben, in Prozent der Höhe; unter 0 rücken sie zusammen. Die Pfeile ▲ ▼ und ↑ ↓ im Feld ändern ihn um 1 %, mit ⇧ um 10 %.")).shortcut("↑ ↓"));
    });
    ui.add_space(FIELD_GAP);
    ui.checkbox(&mut t.kerning, t!("Kerning")).tip(&Tip::new(t!("Kerning"), t!("Setzt Buchstabenpaare wie AV oder To so eng, wie die Schrift es vorsieht. Texte aus älteren Dateien bleiben ohne, damit sie sich nicht verschieben.")));
    // a stencil (#126): the insides of the letters held by bridges
    let strokes = t.single_line();
    ui.add_enabled(!strokes, egui::Checkbox::new(&mut t.stencil, t!("Schablone")))
        .tip(&Tip::new(t!("Schablone"), t!("Stege halten das Innere der Buchstaben (O, A, B …) mit dem Rest, damit beim Ausschneiden nichts herausfällt.")).when_disabled(t!("Eine Einstrich-Schrift hat kein Inneres, das herausfallen könnte")));
    if t.stencil && !strokes {
        row(ui, &t!("Breite der Stege"), |ui| {
            ui.add(mm(&mut t.bridge, 0.1, 100.0)).tip(&Tip::new(t!("Breite der Stege"), t!("Wie breit jeder Steg ist: So viel bleibt quer über dem Buchstaben stehen. Zu schmal, und er bricht leicht.")));
        });
    }
}

fn path(ui: &mut egui::Ui, p: &mut Path) {
    // a checkbox carries its label beside it
    ui.add_space(FIELD_GAP);
    ui.checkbox(&mut p.closed, t!("Geschlossen"));
}

/// A slot shows its radius; the centre line itself is edited on the canvas, node by node, like a
/// polyline.
fn slot(ui: &mut egui::Ui, s: &mut Slot, sizes: &mut Sizes) {
    let r = s.radius;
    size(ui, &t!("Radius"), sizes, Dim::Radius, r, |ui| {
        ui.add(mm(&mut s.radius, 0.1, 10000.0));
    });
}

fn compound(ui: &mut egui::Ui, c: &Compound) {
    row(ui, &t!("Konturen"), |ui| {
        ui.label(c.paths.len().to_string());
    });
}

/// Curves have no stored centre: edit the middle of their bounds and move them with it.
fn curves_center(ui: &mut egui::Ui, shape: &mut Shape, sizes: &mut Sizes) {
    let before = shape.center();
    let mut c = before;
    center(ui, &mut c, Some(sizes));
    if c != before {
        *shape = shape.translated(c[0] - before[0], c[1] - before[1]);
    }
}

/// Fields for several shapes together (a group): the middle of their bounds and their size. Returns
/// the middle and size typed, when one of them changed.
pub fn bounds(ui: &mut egui::Ui, lo: Pt, hi: Pt) -> Option<(Pt, [f64; 2])> {
    let (was_c, was_size) = ([(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0], [hi[0] - lo[0], hi[1] - lo[1]]);
    let (mut c, mut size) = (was_c, was_size);
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        center(ui, &mut c, None);
        // a side without extent (a straight line) has no size to type
        let [w, h] = &mut size;
        for (label, v) in [(t!("Breite"), w), (t!("Höhe"), h)] {
            row(ui, &label, |ui| {
                ui.add_enabled(*v > 1e-9, mm(v, 0.1, 10000.0));
            });
        }
    });
    (c != was_c || size != was_size).then_some((c, size))
}

/// Fields for `shape`; a text's font is chosen with `fonts`, its sizes are typed as `sizes` say.
/// Returns whether anything changed on the shape (what is typed into a size is in `sizes.taken`).
pub fn edit(ui: &mut egui::Ui, shape: &mut Shape, fonts: &mut FontPicker, sizes: &mut Sizes) -> bool {
    let before = shape.clone();
    heading(ui, &t!(shape.label()));
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        if matches!(shape, Shape::Path(_) | Shape::Compound(_) | Shape::Spline(_)) {
            curves_center(ui, shape, sizes);
        }
        match shape {
            Shape::Rect(r) => rect(ui, r, sizes),
            Shape::Circle(c) => circle(ui, c, sizes),
            Shape::Arc(a) => arc(ui, a, sizes),
            Shape::Ellipse(e) => ellipse(ui, e, sizes),
            Shape::Polygon(p) => polygon(ui, p, sizes),
            Shape::Text(t) => text(ui, t, fonts, sizes),
            Shape::Path(p) => path(ui, p),
            Shape::Compound(c) => compound(ui, c),
            Shape::Slot(s) => slot(ui, s, sizes),
            Shape::Generated(g) => center(ui, &mut g.origin, None),
            Shape::Spline(_) | Shape::RefImage(_) => {}
        }
    });
    *shape != before
}

/// Whether the middle the panel shows for `shape` is the middle of its bounds, so a typed one can
/// be held by a distance to it; an arc, a polygon, a text and a plugin's shape show another point.
pub fn centre_is_box_middle(shape: &Shape) -> bool {
    matches!(shape, Shape::Rect(_) | Shape::Circle(_) | Shape::Ellipse(_) | Shape::Path(_) | Shape::Compound(_) | Shape::Spline(_))
}
