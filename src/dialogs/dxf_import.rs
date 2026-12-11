//! The window that asks how to read a DXF file before it comes in: in which unit, when the file
//! names none (#66), and which of its layers, each on a layer of the program or all on the active
//! one (#68).

use crate::app::*;
use crate::import::dxf::{Options, Scan};
use std::path::{Path, PathBuf};

/// A DXF file waiting to be imported, and what has been chosen for it so far.
pub(in crate::app) struct DxfAsk {
    path: PathBuf,
    scan: Scan,
    /// Drawn in inches (only asked when the file names no unit).
    inches: bool,
    /// Which of `scan.layers` come in.
    chosen: Vec<bool>,
    /// Each layer of the file onto the layer of the program named like it.
    as_layers: bool,
}

impl DxfAsk {
    /// Every layer chosen; inches first when the file says it was drawn in imperial measure, else
    /// the unit of the document.
    pub(in crate::app) fn new(path: &Path, scan: Scan, document_in_inches: bool) -> DxfAsk {
        let chosen = vec![true; scan.layers.len()];
        DxfAsk { path: path.to_path_buf(), inches: scan.inches_likely || document_in_inches, chosen, as_layers: true, scan }
    }

    /// How the file is to be read, and whether its layers become layers of the program.
    fn options(&self) -> (Options, bool) {
        let scale = self.scan.unit.is_none().then_some(if self.inches { 25.4 } else { 1.0 });
        let skip = self.scan.layers.iter().zip(&self.chosen).filter(|(_, on)| !**on).map(|(l, _)| l.name.clone()).collect();
        (Options { scale, skip }, self.as_layers && self.scan.layers.len() > 1)
    }
}

impl App {
    pub(in crate::app) fn dxf_import_ui(&mut self, ctx: &egui::Context) {
        let Some(ask) = &mut self.dxf_ask else { return };
        let (mut import, mut close) = (false, false);
        let name = ask.path.file_name().map_or_else(|| ask.path.to_string_lossy().into_owned(), |n| n.to_string_lossy().into_owned());
        dialogs::window("dxf_import", ctx).anchor(Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
            ui.set_width(420.0);
            if dialogs::header(ui, &t!("DXF importieren")) {
                close = true;
            }
            ui.label(egui::RichText::new(&name).strong().color(ink())).tip(&Tip::new(name.clone(), ask.path.to_string_lossy()));
            if ask.scan.unit.is_none() {
                dialog_group(ui, &t!("Einheit"), |ui| {
                    ui.label(egui::RichText::new(t!("Die Datei nennt keine Einheit. In welcher wurde sie gezeichnet?")).color(ink()));
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        super::job::row_label(ui, &t!("Einheit"));
                        segmented(ui, &mut ask.inches, [(false, "mm".to_string()), (true, t!("Zoll"))]);
                    });
                    if ask.scan.inches_likely {
                        ui.label(egui::RichText::new(t!("Die Datei ist auf Zollmaße eingestellt.")).small().color(muted()));
                    }
                });
            }
            if ask.scan.layers.len() > 1 {
                dialog_group(ui, &t!("Ebenen"), |ui| {
                    ui.horizontal(|ui| {
                        if ui.small_button(t!("Alle")).clicked() {
                            ask.chosen.iter_mut().for_each(|c| *c = true);
                        }
                        if ui.small_button(t!("Keine")).clicked() {
                            ask.chosen.iter_mut().for_each(|c| *c = false);
                        }
                    });
                    ui.add_space(2.0);
                    egui::ScrollArea::vertical().max_height(220.0).auto_shrink([false, true]).show(ui, |ui| {
                        for (layer, on) in ask.scan.layers.iter().zip(ask.chosen.iter_mut()) {
                            ui.horizontal(|ui| {
                                ui.checkbox(on, egui::RichText::new(&layer.name).color(ink()));
                                let mut note = t!("%{n} Formen", n = layer.shapes);
                                if layer.off {
                                    note = format!("{note}, {}", t!("ausgeschaltet"));
                                }
                                if layer.frozen {
                                    note = format!("{note}, {}", t!("eingefroren"));
                                }
                                ui.label(egui::RichText::new(note).small().color(muted()));
                            });
                        }
                    });
                    ui.add_space(4.0);
                    ui.separator();
                    let title = t!("Als CncCraft-Ebenen übernehmen");
                    ui.checkbox(&mut ask.as_layers, &title).tip(&Tip::new(title.clone(), t!("Jede Ebene der Datei kommt auf die gleichnamige Ebene hier; fehlt sie, wird sie angelegt. Sonst kommt alles auf die aktive Ebene.")));
                });
            }
            let any = ask.scan.layers.len() <= 1 || ask.chosen.contains(&true);
            dialog_buttons(ui, |ui| {
                let title = t!("Importieren");
                let button = egui::Button::new(egui::RichText::new(&title).strong().color(INK)).fill(ACCENT).min_size(Vec2::new(100.0, 30.0)).rounding(4.0);
                let tip = Tip::new(title.clone(), t!("Liest die Datei so ein.")).when_disabled(t!("Mindestens eine Ebene wählen."));
                if ui.add_enabled(any, button).tip(&tip).clicked() {
                    import = true;
                }
                ui.add_space(4.0);
                if ui.add(egui::Button::new(t!("Abbrechen")).min_size(Vec2::new(100.0, 30.0)).rounding(4.0)).clicked() {
                    close = true;
                }
            });
        });
        if import {
            if let Some(ask) = self.dxf_ask.take() {
                let (opts, as_layers) = ask.options();
                self.import_with(&ask.path, &opts, as_layers);
            }
        } else if close {
            self.dxf_ask = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import::dxf::Layer;

    fn layer(name: &str) -> Layer {
        Layer { name: name.into(), shapes: 1, off: false, frozen: false }
    }

    #[test]
    fn the_unit_is_given_only_for_a_file_without_one_and_the_layers_left_out_are_skipped() {
        let scan = Scan { unit: None, inches_likely: true, layers: vec![layer("Kontur"), layer("Maße")] };
        let mut ask = DxfAsk::new(Path::new("/a.dxf"), scan, false);
        assert!(ask.inches, "a file set to imperial measure starts in inches");
        ask.chosen[1] = false;
        assert_eq!(ask.options(), (Options { scale: Some(25.4), skip: vec!["Maße".into()] }, true));
        ask.inches = false;
        ask.as_layers = false;
        assert_eq!(ask.options(), (Options { scale: Some(1.0), skip: vec!["Maße".into()] }, false));

        let named = Scan { unit: Some("mm"), inches_likely: false, layers: vec![layer("0")] };
        let ask = DxfAsk::new(Path::new("/b.dxf"), named, true);
        assert_eq!(ask.options(), (Options::default(), false), "a unit the file names and a single layer leave nothing to choose");
    }
}
