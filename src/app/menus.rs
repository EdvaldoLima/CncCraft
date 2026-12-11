//! The program's menus: Datei, Bearbeiten, Ansicht and Hilfe, each at the top
//! level of the menu bar in the title bar (see `layout::title_bar`). Every entry with keys
//! shows them from the shortcut table.

use super::shortcuts::{self, Action};
use super::{App, DrawTool};
use crate::app::tooltip::{Tip, WithTip};

impl App {
    /// The menus, one button each in the menu bar. Every button's and item's screen rect is
    /// recorded as it is drawn (by menu name / command id), so a script's menu command can open the
    /// real menu with the cursor and click the item (see `menu_drive.rs`).
    pub(super) fn menus(&mut self, ui: &mut egui::Ui) {
        let b = ui.menu_button(t!("Datei"), |ui| self.file_menu(ui));
        self.menu_button_rects.insert("Datei".into(), b.response.rect);
        let b = ui.menu_button(t!("Bearbeiten"), |ui| self.edit_menu(ui));
        self.menu_button_rects.insert("Bearbeiten".into(), b.response.rect);
        let b = ui.menu_button(t!("Ansicht"), |ui| self.view_menu(ui));
        self.menu_button_rects.insert("Ansicht".into(), b.response.rect);
        let b = ui.menu_button(t!("Hilfe"), |ui| {
            if ui.button(t!("Nach Updates suchen…")).clicked() {
                self.update_dialog = true;
                self.update.check();
                ui.close_menu();
            }
            if ui.button(t!("Plugins…")).clicked() {
                self.open_plugins(None);
                ui.close_menu();
            }
            if ui.button(t!("Automation…")).clicked() {
                self.script_open = true;
                ui.close_menu();
            }
            self.menu_item(ui, &t!("Tastenkürzel"), Action::Shortcuts, true);
            ui.separator();
            if ui.button(t!("CncCraft auf GitHub")).clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab("https://github.com/freegroup/CncCraft"));
                ui.close_menu();
            }
            if ui.button(t!("Hilfe")).clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(crate::lang::Lang::current().site_url("hilfe/Help/page/home/index.html")));
                ui.close_menu();
            }
            ui.separator();
            if ui.button(t!("Über CncCraft")).clicked() {
                self.about = true;
                ui.close_menu();
            }
        });
        self.menu_button_rects.insert("Hilfe".into(), b.response.rect);
    }

    fn file_menu(&mut self, ui: &mut egui::Ui) {
        self.menu_item(ui, &t!("Neu…"), Action::New, true);
        self.menu_item(ui, &t!("Öffnen…"), Action::Open, true);
        if ui.button(t!("Beispiel öffnen")).clicked() {
            self.guarded(Some(ui.ctx()), super::Pending::Example);
            ui.close_menu();
        }
        // the recently opened projects, like "Open Recent" in Word (newest first)
        ui.add_enabled_ui(!self.recent_files.is_empty(), |ui| {
            ui.menu_button(t!("Zuletzt verwendet öffnen"), |ui| {
                let mut open: Option<std::path::PathBuf> = None;
                for path in &self.recent_files {
                    let name = path.file_stem().map_or_else(|| path.display().to_string(), |s| s.to_string_lossy().into_owned());
                    if ui.button(name.clone()).tip(&Tip::new(name, path.display().to_string())).clicked() {
                        open = Some(path.clone());
                    }
                }
                ui.separator();
                if ui.button(t!("Liste leeren")).clicked() {
                    self.recent_files.clear();
                    ui.close_menu();
                }
                if let Some(path) = open {
                    self.guarded(Some(ui.ctx()), super::Pending::OpenRecent(path));
                    ui.close_menu();
                }
            });
        });
        ui.separator();
        self.menu_item(ui, &t!("Speichern"), Action::Save, true);
        self.menu_item(ui, &t!("Speichern unter…"), Action::SaveAs, true);
        if ui.button(t!("Werkzeugwege speichern…")).clicked() {
            self.export_dialog = true;
            ui.close_menu();
        }
        if ui.button(t!("Exportieren…")).clicked() {
            self.open_export_file();
            ui.close_menu();
        }
        ui.separator();
        if ui.button(t!("Startseite")).clicked() {
            self.start_page = true;
            ui.close_menu();
        }
    }

    fn edit_menu(&mut self, ui: &mut egui::Ui) {
        let (can_undo, can_redo, any) = (self.history.can_undo(), self.history.can_redo(), !self.edit.selection.is_empty());
        self.menu_item(ui, &t!("Rückgängig"), Action::Undo, can_undo);
        self.menu_item(ui, &t!("Wiederholen"), Action::Redo, can_redo);
        ui.separator();
        self.menu_item(ui, &t!("Ausschneiden"), Action::Cut, any);
        self.menu_item(ui, &t!("Kopieren"), Action::Copy, any);
        let can_paste = !self.clipboard.is_empty();
        self.menu_item(ui, &t!("Einfügen"), Action::Paste, can_paste);
        self.menu_item(ui, &t!("Duplizieren"), Action::Duplicate, any);
        self.menu_item(ui, &t!("Löschen"), Action::Delete, any);
        ui.separator();
        self.menu_item(ui, &t!("Gruppieren"), Action::Group, self.selection_can_group());
        self.menu_item(ui, &t!("Gruppe auflösen"), Action::Ungroup, self.selection_has_group());
        ui.separator();
        self.menu_item(ui, &t!("Alles auswählen"), Action::SelectAll, true);
        self.menu_item(ui, &t!("Knoten bearbeiten"), Action::NodeEdit, any || self.tool == DrawTool::NodeEdit);
        if ui.add_enabled(self.edit.selection.len() == 1, egui::Button::new(t!("Maße bearbeiten")).shortcut_text("↩")).clicked() {
            self.open_selected_dims();
            ui.close_menu();
        }
        ui.separator();
        if ui.button(t!("Werkstück einrichten…")).clicked() {
            self.job_dialog = Some((self.doc.job.clone(), false));
            ui.close_menu();
        }
    }

    fn view_menu(&mut self, ui: &mut egui::Ui) {
        self.menu_item(ui, &t!("2D-Ansicht"), Action::View2D, true);
        self.menu_item(ui, &t!("3D-Ansicht"), Action::View3D, true);
        if ui.checkbox(&mut self.cam.perspective, t!("Perspektivische Darstellung (3D)")).clicked() {
            ui.close_menu();
        }
        self.menu_item(ui, &t!("Ganze Ansicht"), Action::FitView, true);
        self.menu_item(ui, &t!("Auf die Auswahl zoomen"), Action::ZoomSelection, true);
        self.menu_item(ui, &t!("Vergrößern"), Action::ZoomIn, true);
        self.menu_item(ui, &t!("Verkleinern"), Action::ZoomOut, true);
        // the design follows the system, or is light or dark
        ui.menu_button(t!("Design"), |ui| {
            use crate::theme::Choice;
            for (choice, name) in [(Choice::System, t!("System")), (Choice::Light, t!("Hell")), (Choice::Dark, t!("Dunkel"))] {
                if ui.radio(self.theme_choice == choice, name).clicked() {
                    let ctx = ui.ctx().clone();
                    self.set_theme_choice(&ctx, choice);
                    ui.close_menu();
                }
            }
        });
        ui.separator();
        // every worksheet decoration can be shown or hidden on its own; the grid isn't listed
        // here — its lines have their own toolbar switch, and the decoration also draws the
        // board's edge, which always stays
        ui.label(egui::RichText::new(t!("Arbeitsfläche")).strong());
        for (name, shown) in self.sheet.switches() {
            if name == "Raster" {
                continue;
            }
            ui.checkbox(shown, t!(name));
        }
        ui.separator();
        // the 3D view's decorations, too
        ui.label(egui::RichText::new(t!("3D-Ansicht")).strong());
        for (name, shown) in self.view_decos.switches() {
            ui.checkbox(shown, t!(name));
        }
        ui.separator();
        let resp = ui.checkbox(&mut self.show_dims, t!("Maße anzeigen"));
        self.menu_item_rects.insert("view.toggleDimensions", resp.rect);
    }

    /// A menu entry showing its keys from the shortcut table; runs the action when clicked. Records
    /// the item's screen rect by its command id (when it is a catalog command), so the visible-menu
    /// driver can move the cursor onto it.
    pub(super) fn menu_item(&mut self, ui: &mut egui::Ui, label: &str, action: Action, enabled: bool) {
        let button = egui::Button::new(label).shortcut_text(shortcuts::keys_for(action));
        let resp = ui.add_enabled(enabled, button);
        if let Some(id) = super::agent::cmd_id_for_action(action) {
            self.menu_item_rects.insert(id, resp.rect);
        }
        if resp.clicked() {
            self.run(action);
            ui.close_menu();
        }
    }
}
