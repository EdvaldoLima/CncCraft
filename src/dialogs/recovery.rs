//! The offer at the start to restore unsaved work that a program left behind when it ended without
//! being asked (#94).

use crate::app::*;
use crate::recovery::Left;

/// When a copy was written, as `lang` writes date and time.
pub(in crate::app) fn written_at(at: std::time::SystemTime, lang: crate::lang::Lang) -> String {
    let at: chrono::DateTime<chrono::Local> = at.into();
    let format = match lang {
        crate::lang::Lang::De => "%d.%m.%Y, %H:%M",
        crate::lang::Lang::En => "%Y-%m-%d, %H:%M",
        crate::lang::Lang::PtBr => "%d/%m/%Y %H:%M",
        crate::lang::Lang::Zh => "%Y年%m月%d日 %H:%M",
    };
    at.format(format).to_string()
}

impl App {
    pub(in crate::app) fn recovery_ui(&mut self, ctx: &egui::Context) {
        // WHY the newest first and one at a time: two programs that both ended this way are rare,
        // and one question per drawing reads better than a list
        let Some(left) = self.left_behind.first().cloned() else { return };
        let name = left.original.as_ref().and_then(|p| p.file_stem()).map_or_else(|| t!("Neu"), |s| s.to_string_lossy().into_owned());
        let mut answer: Option<bool> = None;
        let mut later = false;
        dialogs::window("recovery", ctx).anchor(Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
            ui.set_width(400.0);
            if dialogs::header(ui, &t!("Ungesicherte Arbeit wiederherstellen?")) {
                later = true;
            }
            ui.label(egui::RichText::new(t!("CncCraft wurde beendet, bevor die Änderungen an „%{name}“ gespeichert waren.", name = name)).strong().color(ink()));
            ui.add_space(4.0);
            ui.label(egui::RichText::new(t!("Eine Sicherung vom %{time} ist vorhanden.", time = written_at(left.written, crate::lang::Lang::current()))).color(muted()));
            if let Some(original) = &left.original {
                ui.label(egui::RichText::new(original.display().to_string()).small().color(muted()));
            }
            dialog_buttons(ui, |ui| {
                let restore = egui::Button::new(egui::RichText::new(t!("Wiederherstellen")).strong().color(INK)).fill(ACCENT).min_size(Vec2::new(120.0, 30.0)).rounding(4.0);
                if ui.add(restore).tip(&Tip::new(t!("Wiederherstellen"), t!("Öffnet die gesicherte Zeichnung. Sie gilt als ungespeichert, bis sie gespeichert wird; die Datei auf der Festplatte bleibt bis dahin, wie sie war."))).clicked() {
                    answer = Some(true);
                }
                let discard = egui::Button::new(t!("Verwerfen")).min_size(Vec2::new(100.0, 30.0)).rounding(4.0);
                if ui.add(discard).tip(&Tip::new(t!("Verwerfen"), t!("Löscht die Sicherung. Die Änderungen darin sind dann verloren."))).clicked() {
                    answer = Some(false);
                }
            });
        });
        match answer {
            // WHY asked first: the start page stays usable under this window, so another drawing
            // may have been opened and changed meanwhile; the others wait for the next start, as
            // restoring a second one would replace this one
            Some(true) => {
                self.left_behind.clear();
                self.guarded(Some(ctx), Pending::Restore(left));
            }
            Some(false) => {
                if let Some(store) = &self.recovery {
                    store.remove(&left.id);
                }
                self.left_behind.remove(0);
            }
            // WHY kept: closed without an answer, the copy is offered again at the next start
            None if later => self.left_behind.clear(),
            None => {}
        }
    }

    /// Put the drawing of a copy left behind in place of the one drawn. It belongs to the file it
    /// was kept for, and counts as not saved.
    pub(in crate::app) fn restore_left(&mut self, left: Left) {
        let Some(store) = self.recovery.clone() else { return };
        let read = store.text(&left.id).map_err(|e| e.to_string()).and_then(|t| Document::from_file(&t).map_err(|e| e.to_string()));
        let loaded = match read {
            Ok(loaded) => loaded,
            Err(e) => {
                // WHY the copy stays: it may come from a newer version of the program, which can read it
                self.open_failed = Some(crate::app::project_io::OpenFailure::of(&store.copy(&left.id), e));
                return;
            }
        };
        self.take_document(loaded);
        self.path = left.original;
        // WHY: the drawing was never saved like this, so it counts as changed until it is (also
        // after the first frame, which would otherwise take it as the saved one)
        self.saved_text = RESTORED.into();
        self.rebase = false;
        self.keep_aside();
        match &self.keeper {
            Some(keeper) => keeper.take_over(&left.id),
            None => store.remove(&left.id),
        }
    }
}

/// What the saved text is taken to be for a restored drawing: no drawing's project text.
const RESTORED: &str = "restored";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_time_of_a_copy_reads_as_the_language_writes_it() {
        let at = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_800_000_000);
        let local: chrono::DateTime<chrono::Local> = at.into();
        assert_eq!(written_at(at, crate::lang::Lang::De), local.format("%d.%m.%Y, %H:%M").to_string());
        assert_eq!(written_at(at, crate::lang::Lang::En), local.format("%Y-%m-%d, %H:%M").to_string());
        assert_eq!(written_at(at, crate::lang::Lang::PtBr), local.format("%d/%m/%Y %H:%M").to_string());
        assert!(written_at(at, crate::lang::Lang::Zh).contains('年'));
    }
}
