//! The scan window ([`crate::scan`]) in the app: it is opened from the tool column, and what the
//! person asks for in it is done here — the calibration sheet shown, the outline put into the
//! drawing (kept as a plugin, when so asked).

use super::*;
use crate::scan::{Asked, Ring, ScanWindow};
use cnc_vision::plugin::{Piece, Point};
use cnc_vision::{sheet, Mm};

impl App {
    /// Open the scan window (the camera starts).
    pub(super) fn open_scan(&mut self, ctx: &egui::Context) {
        if self.scan.is_none() {
            self.scan = Some(ScanWindow::new(ctx, self.camera_choices.clone()));
        }
    }

    /// The scan window, while it is open.
    pub(super) fn scan_window_ui(&mut self, ctx: &egui::Context) {
        let Some(scan) = &mut self.scan else { return };
        if scan.camera_choices() != &self.camera_choices {
            self.camera_choices = scan.camera_choices().clone();
        }
        let window = &self.plugin_window;
        match scan.show(ctx, window.can_save(), &|key| window.has(key)) {
            Asked::Nothing => {}
            Asked::Close => self.scan = None,
            Asked::ShowSheet => self.show_calibration_sheet(),
            Asked::Take(taken) => {
                if self.take_scan(taken) {
                    self.scan = None;
                }
            }
        }
    }

    /// Show the calibration sheet: written as a PDF into the temporary folder and opened in the
    /// system's program for PDFs, to be printed (or kept) from there.
    fn show_calibration_sheet(&mut self) {
        let words = sheet::Words { title: t!("CncCraft – Kalibrierblatt"), print: t!("In Originalgröße (100 %) drucken, nicht „An Seite anpassen“"), bar: t!("100 mm – nachmessen"), middle: t!("Gegenstand mittig hinlegen") };
        let path = std::env::temp_dir().join(format!("{}.pdf", t!("Kalibrierblatt")));
        let _ = crate::safefile::write(&path, &sheet::pdf(&words)).and_then(|()| crate::desktop::open(&path));
    }

    /// Put the scanned outline into the middle of the drawing, selected, as one undo step: each
    /// edge a path or a circle of its own, as the scan window showed it (one plugin shape instead,
    /// when it is kept as a plugin). Returns whether it was put in.
    fn take_scan(&mut self, taken: crate::scan::Taken) -> bool {
        let view = self.in_view().unwrap_or(([0.0, 0.0], [self.doc.job.width, self.doc.job.height]));
        let at = [(view.0[0] + view.1[0]) / 2.0, (view.0[1] + view.1[1]) / 2.0];
        let before = self.snapshot();
        let ids = if let Some((name, key)) = &taken.plugin {
            let [w, h] = taken.size;
            let help = t!("Gescannte Kontur, %{w} × %{h} mm", w = format!("{w:.1}"), h = format!("{h:.1}"));
            let pieces: Vec<Piece> = taken.rings.iter().map(piece).collect();
            if self.plugin_window.put(key, &cnc_vision::plugin::source(name, &help, &pieces)).is_err() {
                return false;
            }
            self.plugins_changed(std::slice::from_ref(key));
            match self.doc.add_generated(key, cnc_plugins::Values::new(), at) {
                Ok(id) => vec![id],
                Err(_) => return false,
            }
        } else {
            let moved = |p: Mm| [p[0] + at[0], p[1] + at[1]];
            // WHY no group or compound around them: a hole is a shape of its own, as one drawn by hand
            taken
                .rings
                .iter()
                .map(|ring| match ring.mapped(moved) {
                    Ring::Circle { centre, radius } => self.add_shape(Shape::Circle(shape_edit::Circle::new(centre, radius))),
                    Ring::Path(nodes) => self.add_shape(Shape::Spline(shape_edit::Spline::new(nodes, true))),
                })
                .collect()
        };
        // WHY: the active layer may be an image layer; an outline belongs on a vector layer
        for item in self.doc.shapes.iter_mut().filter(|s| ids.contains(&s.id)) {
            item.layer = self.doc.layers.vector_layer_for(item.layer);
            self.doc.layers.set_visible(item.layer, true);
        }
        self.push_undo_from(before);
        self.start_page = false;
        self.mode = ViewMode::TwoD;
        self.edit.selection = ids;
        self.recompute_all();
        true
    }
}

/// `ring` as the plugin draws it.
fn piece(ring: &Ring) -> Piece {
    match ring {
        Ring::Circle { centre, radius } => Piece::Circle { centre: *centre, radius: *radius },
        Ring::Path(nodes) => Piece::Path(nodes.iter().map(|n| Point { pos: n.pos, into: n.cp_in, out: n.cp_out }).collect()),
    }
}
