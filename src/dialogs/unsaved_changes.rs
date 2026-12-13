//! The question "Änderungen speichern?" before changes would be lost.

use crate::app::*;

impl App {
    /// The question "Save the changes?" when closing or replacing a document with changes.
    pub(in crate::app) fn unsaved_ui(&mut self, ctx: &egui::Context) {
        let Some(what) = self.unsaved.clone() else { return };
        let mut answer: Option<u8> = None;
        dialogs::window("Änderungen speichern?", ctx)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_width(380.0);
                if dialogs::header(ui, &t!("Änderungen speichern?")) {
                    answer = Some(2);
                }
                let name = self.path.as_ref().and_then(|p| p.file_stem()).map_or_else(|| t!("Neu"), |s| s.to_string_lossy().into_owned());
                // the usual wording of the question: "Do you want to save the changes to … [before
                // closing]?"
                let ask = match what {
                    Pending::Close => t!("Möchten Sie die Änderungen vor dem Schließen nach „%{name}“ speichern?", name = name),
                    _ => t!("Möchten Sie die Änderungen nach „%{name}“ speichern?", name = name),
                };
                let then = match what {
                    Pending::Close => t!("Wenn Sie nicht speichern, gehen die Änderungen verloren."),
                    Pending::NewJob | Pending::NewJobWith(_) => t!("Ein neuer Job ersetzt die Zeichnung; ohne Speichern gehen die Änderungen verloren."),
                    Pending::Open => t!("Die andere Datei ersetzt die Zeichnung; ohne Speichern gehen die Änderungen verloren."),
                    Pending::OpenRecent(_) => t!("Die andere Datei ersetzt die Zeichnung; ohne Speichern gehen die Änderungen verloren."),
                    Pending::Example => t!("Das Beispiel ersetzt die Zeichnung; ohne Speichern gehen die Änderungen verloren."),
                    Pending::Restore(_) => t!("Die Sicherung ersetzt die Zeichnung; ohne Speichern gehen die Änderungen verloren."),
                };
                ui.label(egui::RichText::new(ask).strong().color(ink()));
                ui.label(egui::RichText::new(then).color(muted()));
                dialog_buttons(ui, |ui| {
                    if ui.add(egui::Button::new(egui::RichText::new(t!("Speichern")).strong().color(INK)).fill(ACCENT).min_size(Vec2::new(100.0, 30.0)).rounding(4.0)).clicked() {
                        answer = Some(0);
                    }
                    if ui.add(egui::Button::new(t!("Nicht speichern")).min_size(Vec2::new(120.0, 30.0)).rounding(4.0)).clicked() {
                        answer = Some(1);
                    }
                    if ui.add(egui::Button::new(t!("Abbrechen")).min_size(Vec2::new(90.0, 30.0)).rounding(4.0)).clicked() {
                        answer = Some(2);
                    }
                });
            });
        match answer {
            // once it is saved, the question goes and what was asked for follows; a cancelled save
            // window leaves the question open
            Some(0) => self.save_project(false, move |app| {
                app.unsaved = None;
                if app.thumb_pending != 0 {
                    app.after_thumb = Some(what);
                } else {
                    let ctx = app.egui_ctx.clone();
                    app.run_pending(ctx.as_ref(), what);
                }
            }),
            Some(1) => {
                self.unsaved = None;
                self.discard = true;
                self.run_pending(Some(ctx), what);
            }
            Some(_) => self.unsaved = None,
            None => {}
        }
    }
}
