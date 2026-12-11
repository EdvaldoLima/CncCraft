//! The window that creates or sets up the job: size, material, zero point, travel heights.

use crate::app::*;
use crate::materials::Material;
use crate::widgets::{combo_with_manage, material_swatch};

impl App {
    pub(in crate::app) fn job_dialog_ui(&mut self, ctx: &egui::Context) {
        let Some((job, is_new)) = &mut self.job_dialog else { return };
        let mut ok = false;
        let mut cancel = false;
        // "Verwalten…" was clicked: open the manager on this material
        let mut manage_materials: Option<String> = None;
        let title = if *is_new { t!("Werkstück erstellen") } else { t!("Werkstück einrichten") };
        // WHY: the window speaks the unit being chosen, not the open document's (a new job may
        // be in inches while the drawing behind it is in mm)
        let behind = shape_edit::units::current();
        shape_edit::units::set(shape_edit::units::Unit::of(job.inches));
        let new_job = *is_new;
        dialogs::window("job_dialog_win", ctx)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_width(360.0);
                if dialogs::header(ui, &title) {
                    cancel = true;
                }
                dialog_group(ui, &t!("Größe"), |ui| {
                    // size fields on the left, a 3D block sketch on the right
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            for (label, v, max) in [(t!("Breite (X)"), &mut job.width, 5000.0), (t!("Länge (Y)"), &mut job.height, 5000.0), (t!("Dicke (Z)"), &mut job.thickness, 500.0)] {
                                ui.horizontal(|ui| {
                                    row_label(ui, &label);
                                    ui.add_sized(Vec2::new(110.0, 22.0), crate::widgets::unit_field::length(v, 0.05, max));
                                });
                            }
                        });
                        ui.add_space(10.0);
                        block_sketch(ui);
                    });
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        // the same label size as the size rows above, so it lines up with them
                        row_label(ui, &t!("Einheiten"));
                        // the unit is chosen once, when the job is made: what is typed in the
                        // document means a number in it (#40)
                        if new_job {
                            segmented(ui, &mut job.inches, [(true, t!("Zoll")), (false, "mm".to_string())]);
                        } else {
                            let mut unit = if job.inches { t!("Zoll") } else { "mm".to_string() };
                            ui.add_sized(Vec2::new(110.0, 22.0), egui::TextEdit::singleline(&mut unit).interactive(false).horizontal_align(egui::Align::Min))
                                .tip(&Tip::new(t!("Einheiten"), t!("Die Einheit wird beim Erstellen des Werkstücks gewählt und bleibt dann fest: alle Zahlen und Formeln des Dokuments sind in ihr geschrieben.")));
                        }
                        shape_edit::units::set(shape_edit::units::Unit::of(job.inches));
                    });
                });

                dialog_group(ui, &t!("Material"), |ui| {
                    ui.horizontal(|ui| {
                        row_label(ui, &t!("Material"));
                        let chosen = self.materials.get(&job.material);
                        let label = chosen.map_or_else(|| t!("Bitte wählen …"), |m| m.shown_name());
                        let tip = Tip::new(t!("Material"), t!("Woraus das Werkstück ist. Es bestimmt die Werkzeuge, die empfohlenen Schnittwerte und das Aussehen in der 3D-Vorschau. Verwalten… öffnet die Materialeinstellungen: dort lassen sich Materialien bearbeiten und eigene anlegen."));
                        if combo_with_manage(ui, "job_material", 220.0, &label, Some(&tip), |ui| {
                            for m in self.materials.sorted() {
                                ui.horizontal(|ui| {
                                    material_swatch(ui, &m.look, 16.0);
                                    ui.selectable_value(&mut job.material, m.key.clone(), m.shown_name());
                                });
                            }
                        }) {
                            manage_materials = Some(job.material.clone());
                        }
                    });
                    match self.materials.get(&job.material) {
                        // the details only on request: the box is enough to choose
                        Some(m) => {
                            ui.add_space(2.0);
                            egui::CollapsingHeader::new(egui::RichText::new(t!("Empfehlungen")).color(ink())).id_salt("job_material_advice_fold").default_open(false).show(ui, |ui| material_advice(ui, m));
                        }
                        None => {
                            ui.add_space(4.0);
                            ui.label(egui::RichText::new(t!("Bitte das Material wählen, aus dem das Werkstück gefräst wird.")).color(crate::theme::warning()));
                        }
                    }
                });

                dialog_group(ui, &t!("Nullpunkt"), |ui| {
                    ui.horizontal(|ui| {
                        row_label(ui, &t!("Z-Null"));
                        let mut surf = job.z_zero == ZZero::MaterialSurface;
                        if segmented(ui, &mut surf, [(true, t!("Oberfläche")), (false, t!("Tisch"))]) {
                            job.z_zero = if surf { ZZero::MaterialSurface } else { ZZero::MachineBed };
                        }
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        row_label(ui, &t!("XY-Null"));
                        let mut ll = job.datum == Datum::LowerLeft;
                        if segmented(ui, &mut ll, [(true, t!("Ecke")), (false, t!("Mitte"))]) {
                            job.datum = if ll { Datum::LowerLeft } else { Datum::Center };
                        }
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        row_label(ui, &t!("Sicher Z"));
                        ui.add(crate::widgets::unit_field::length(&mut job.safe_z, 0.5, 100.0));
                        ui.add_space(10.0);
                        ui.label(egui::RichText::new(t!("Start Z")).color(ink()));
                        let least = job.safe_z;
                        ui.add(crate::widgets::unit_field::length(&mut job.home_z, least, 200.0));
                    });
                });

                let has_material = self.materials.get(&job.material).is_some();
                dialog_buttons(ui, |ui| {
                    let primary = if *is_new { t!("Erstellen") } else { t!("Übernehmen") };
                    let button = egui::Button::new(egui::RichText::new(&primary).strong().color(INK)).fill(ACCENT).min_size(Vec2::new(100.0, 30.0)).rounding(4.0);
                    let tip = Tip::new(primary.clone(), t!("Richtet das Werkstück so ein.")).when_disabled(t!("Zuerst das Material wählen."));
                    if ui.add_enabled(has_material, button).tip(&tip).clicked() {
                        ok = true;
                    }
                    ui.add_space(4.0);
                    if ui.add(egui::Button::new(t!("Abbrechen")).min_size(Vec2::new(100.0, 30.0)).rounding(4.0)).clicked() {
                        cancel = true;
                    }
                });
            });
        shape_edit::units::set(behind);
        if let Some(key) = manage_materials {
            self.open_material_dialog(&key);
        }
        if ok {
            let (job, is_new) = self.job_dialog.take().unwrap();
            // the choices made here are where the next new job starts
            self.last_job = Some(job.clone());
            if is_new {
                self.new_job(job);
            } else {
                if self.doc.job != job {
                    self.change(|doc| doc.job = job);
                }
                self.fitted = false;
                self.recompute_all();
            }
        } else if cancel {
            self.job_dialog = None;
        }
    }
}

/// What the chosen material asks for: its look, description, cutting values, cutters and cooling.
fn material_advice(ui: &mut egui::Ui, m: &Material) {
    ui.add_space(2.0);
    ui.horizontal_top(|ui| {
        material_swatch(ui, &m.look, 44.0);
        ui.add_space(4.0);
        ui.vertical(|ui| {
            ui.add(egui::Label::new(egui::RichText::new(m.shown_description()).color(muted())).wrap());
        });
    });
    ui.add_space(4.0);
    egui::Grid::new("job_material_advice").num_columns(2).spacing([8.0, 3.0]).min_col_width(78.0).show(ui, |ui| {
        let row = |ui: &mut egui::Ui, label: String, value: String| {
            ui.label(egui::RichText::new(label).small().color(ink()));
            ui.add(egui::Label::new(egui::RichText::new(value).small().color(muted())).wrap());
            ui.end_row();
        };
        row(ui, t!("Drehzahl"), format!("{} – {}{}", m.rpm_min, m.rpm_max, t!(" U/min")));
        row(ui, t!("Max. Vorschub"), shape_edit::units::feed(m.max_feed));
        row(ui, t!("Max. Zustellung"), t!("%{pct} % des Fräser-Ø je Durchgang", pct = format!("{:.0}", m.depth_ratio * 100.0)));
        row(ui, t!("Fräser"), m.shown_cutter());
        row(ui, t!("Kühlung"), m.shown_coolant());
    });
}

/// The label at the start of a row, as wide as the others so the fields line up.
// WHY a label and a gap, not a sized label: a sized one sits lower than the field beside it,
// a plain one is centred on it like "Start Z"
pub(super) fn row_label(ui: &mut egui::Ui, text: &str) {
    let width = ui.label(egui::RichText::new(text).color(ink())).rect.width();
    ui.add_space((78.0 - width - ui.spacing().item_spacing.x).max(0.0));
}
