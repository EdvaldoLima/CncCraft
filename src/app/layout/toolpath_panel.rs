//! The toolpath panel on the right: the list of toolpaths with their operations on top, the
//! simulation and export below, and the editor window of one toolpath.

use shape_edit::Guid;
use crate::app::{fmt_time, icon_button_tip, App, Editor, Icon, Tip};
use crate::sim;
use crate::theme::{ACCENT, hairline, ink, muted};
use crate::toolpath::Strategy;
use egui::{Color32, Pos2, Rect, Sense, Stroke, Vec2};
use super::tool_column::GAP;
use super::widgets::{draw_pencil, group_container, group_title};
use crate::widgets::eye;
use crate::app::tooltip::WithTip;

/// Where a value between `lo` and `hi` sits on a 0–100 slider (spread logarithmically).
fn to_slider(value: f64, lo: f64, hi: f64) -> f64 {
    (100.0 * (value.clamp(lo, hi) / lo).ln() / (hi / lo).ln()).clamp(0.0, 100.0)
}

/// The value at a place of a 0–100 slider.
fn from_slider(pos: f64, lo: f64, hi: f64) -> f64 {
    lo * (hi / lo).powf((pos / 100.0).clamp(0.0, 1.0))
}

#[cfg(test)]
mod slider_tests {
    use super::{from_slider, to_slider};

    #[test]
    fn the_slider_runs_from_0_to_100_and_back() {
        assert!((to_slider(5.0, 5.0, 400.0)).abs() < 1e-9);
        assert!((to_slider(400.0, 5.0, 400.0) - 100.0).abs() < 1e-9);
        for v in [5.0, 40.0, 123.0, 400.0] {
            assert!((from_slider(to_slider(v, 5.0, 400.0), 5.0, 400.0) - v).abs() < 1e-9);
        }
    }
}

impl App {
    /// The toolpath panel: the list on top, then the create / preview / save tabs. Folds to a
    /// narrow strip with the arrow.
    pub(in crate::app) fn toolpath_panel(&mut self, ctx: &egui::Context) {
        if !self.paths_open {
            egui::SidePanel::right("toolpaths_folded").exact_width(30.0).resizable(false).frame(egui::Frame::none().fill(crate::theme::surface()).inner_margin(4.0).stroke(Stroke::new(1.0_f32, hairline()))).show(ctx, |ui| {
                // WHY: an open dialog is modal: nothing behind it may change the drawing
                if crate::app::dialogs::any_open(ui.ctx()) {
                    ui.disable();
                }
                let unfold = ui.button("‹").tip(&Tip::new(t!("Werkzeugpfade zeigen"), ""));
                // where it is, for the panel commands that click it with the visible mouse
                self.control_rects.insert("panel.milling", unfold.rect);
                if unfold.clicked() {
                    self.paths_open = true;
                }
            });
            return;
        }
        egui::SidePanel::right("toolpaths").exact_width(360.0).resizable(false).frame(egui::Frame::none().fill(crate::theme::panel()).inner_margin(egui::Margin::symmetric(10.0, 8.0)).stroke(Stroke::new(1.0_f32, crate::theme::separator()))).show(ctx, |ui| {
            // WHY: an open dialog is modal: nothing behind it may change the drawing
            if crate::app::dialogs::any_open(ui.ctx()) {
                ui.disable();
            }
            // the bottom container is laid out first, so it keeps its place; the top container
            // takes the room that is left
            egui::TopBottomPanel::bottom("toolpath_bottom").frame(egui::Frame::none().inner_margin(egui::Margin { left: 0.0, right: 0.0, top: 8.0, bottom: 0.0 })).show_separator_line(false).show_inside(ui, |ui| {
                group_container().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    group_title(ui, &t!("Simulation & Export"), |_| {});
                    self.preview_tab(ui);
                });
            });
            group_container().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_min_height(ui.available_height().max(60.0));
                group_title(ui, &t!("Werkzeugpfade"), |ui| {
                    let fold = ui.button("›").tip(&Tip::new(t!("Werkzeugpfade einklappen"), ""));
                    self.control_rects.insert("panel.milling", fold.rect);
                    if fold.clicked() {
                        self.paths_open = false;
                    }
                });
                // the workpiece first: it is what everything else depends on
                self.setup_row(ui);
                ui.add_space(6.0);
                // the operations that can be added
                self.operation_buttons(ui);
                ui.add_space(6.0);
                // the paths made so far: they fill what is left and scroll when there are many
                egui::Frame::none().fill(crate::theme::panel()).stroke(Stroke::new(1.0_f32, hairline())).rounding(4.0).inner_margin(4.0).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.set_min_height(ui.available_height().max(60.0));
                    egui::ScrollArea::vertical().id_salt("toolpath_list").auto_shrink([false, false]).show(ui, |ui| {
                        self.toolpath_list(ui);
                        self.time_note(ui);
                    });
                });
            });
        });
        self.editor_window(ctx);
    }

    /// The first entry of the panel: the board (size and material), clickable to set it up.
    fn setup_row(&mut self, ui: &mut egui::Ui) {
        let valid = self.doc.job.width > 0.0 && self.doc.job.height > 0.0 && self.doc.job.thickness > 0.0;
        let resp = egui::Frame::none().fill(crate::theme::surface()).stroke(Stroke::new(1.0_f32, hairline())).rounding(4.0).inner_margin(egui::Margin::symmetric(6.0, 5.0)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            // the "Platten-Setup" row with its valid/warning mark
            ui.horizontal(|ui| {
                // only a problem is marked: a tick on every good board said nothing
                if !valid {
                    ui.label(egui::RichText::new("⚠").color(crate::theme::warning())).tip(&Tip::new(t!("Platte ungültig"), t!("Die Platte hat keine gültige Größe: bitte einrichten")));
                }
                ui.label(egui::RichText::new(t!("Werkstück")).color(ink()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(format!("{} × {} × {}", shape_edit::units::num(self.doc.job.width), shape_edit::units::num(self.doc.job.height), shape_edit::units::len(self.doc.job.thickness))).color(muted()));
                    ui.label(egui::RichText::new(self.materials.label(&self.doc.job.material)).color(muted()));
                    crate::widgets::material_swatch(ui, self.materials.get(&self.doc.job.material).map_or("", |m| m.look.as_str()), 16.0);
                });
            });
        });
        let click = ui.interact(resp.response.rect, egui::Id::new("setup_row"), Sense::click());
        if click.hovered() {
            ui.painter().rect_stroke(resp.response.rect, 4.0, Stroke::new(1.0_f32, crate::theme::icon_line()));
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if click.tip(&Tip::new(t!("Werkstück"), t!("Werkstück einrichten: Größe, Material, Nullpunkt"))).clicked() {
            self.job_dialog = Some((self.doc.job.clone(), false));
        }
    }

    /// The six operations a toolpath can be made with.
    fn operation_buttons(&mut self, ui: &mut egui::Ui) {
        let ops: [(Icon, &str, String, String); 6] = [
            (Icon::Cutout, "cutout", t!("Ausschnitt"), t!("Trennt das Teil aus der Platte heraus: Der Fräser läuft außen um die Kontur und schneidet in mehreren Durchgängen ganz durch. Haltestege halten das Teil fest, bis alles fertig ist; danach werden sie von Hand durchtrennt.")),
            (Icon::Profile, "profile", t!("Profil"), t!("Fräst entlang der gewählten Vektoren bis zur Zieltiefe – außen, innen oder genau auf der Linie. Für Konturen, Nuten und Kanten. Offene Linien werden hin und her gefräst, Tiefe für Tiefe.")),
            (Icon::Pocket, "pocket", t!("Tasche"), t!("Räumt die Fläche innerhalb geschlossener Vektoren bis zur Zieltiefe aus: als Ringe von innen nach außen, hin und her im Raster oder als eine durchgehende Spirale. Flächen innerhalb der Tasche bleiben als Inseln stehen.")),
            (Icon::Slot, "slot", t!("Nut"), t!("Fräst eine Nut entlang der gewählten Vektoren: auf der Linie, links oder rechts davon versetzt. Bei offenen Linien bestimmt die Kappe, ob der Fräser bis zum Endpunkt reicht (außen) oder vorher stoppt (innen).")),
            (Icon::Drill, "drill", t!("Bohren"), t!("Bohrt in der Mitte jedes gewählten Kreises bzw. jeder geschlossenen Kontur ein Loch bis zur Zieltiefe. Gebohrt wird in gleich großen Hüben; nach jedem Hub fährt der Bohrer ganz heraus, damit die Späne abgeführt werden.")),
            (Icon::VCarve, "vcarve", t!("V-Carving"), t!("Graviert mit einem V-Fräser: Die Tiefe folgt der Breite der Form – schmale Stellen bleiben flach, breite werden tief. So entstehen scharfe Kanten und Ecken, ideal für Schrift und Ornamente.")),
        ];
        let n = ops.len() as f32;
        let icon_size = 38.0_f32;
        let avail = ui.available_width();
        let even_gap = ((avail - n * icon_size) / (n - 1.0)).max(GAP);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(even_gap, GAP);
            for (icon, kind, header, text) in ops {
                let on = self.editor.as_ref().is_some_and(|e| e.kind == kind && e.index.is_none());
                let tip = Tip::new(header, text).big();
                let resp = icon_button_tip(ui, icon, on, tip);
                // where each operation button is, for add_toolpath to click it with the visible mouse
                self.control_rects.insert(op_control(kind), resp.rect);
                if resp.clicked() {
                    self.open_editor(kind);
                }
            }
        });
    }

    fn preview_tab(&mut self, ui: &mut egui::Ui) {
        // the three buttons in one row: the animated simulation, the finished carving at once, and
        // the export (which asks in its own window); a reset only while there is something to reset
        let gap = ui.spacing().item_spacing.x;
        let width = ((ui.available_width() - 2.0 * gap) / 3.0).floor();
        ui.horizontal(|ui| {
            let size = Vec2::new(width, 28.0);
            // the simulate button turns into a stop button while the animation runs: starting it
            // plays from the start, stopping it freezes the carving where it is (still shown)
            let running = self.simulating();
            let (label, hint) = if running {
                (t!("■ Stopp"), t!("Hält die Simulation an; das bisher Gefräste bleibt sichtbar"))
            } else {
                (t!("▶ Simulieren"), t!("Spielt das Fräsen von vorne ab"))
            };
            // the simulation plays the G-code: none is made while the document has errors
            let blocked = if running { None } else { self.no_gcode_why(&self.preview_indices()) };
            let simulate = ui.add_enabled(blocked.is_none(), egui::Button::new(label.clone()).min_size(size)).tip(&Tip::new(label, hint).when_disabled(blocked.clone().unwrap_or_default()));
            self.control_rects.insert("milling.simulate", simulate.rect);
            if simulate.clicked() {
                if running {
                    self.stop_simulation();
                } else {
                    self.start_preview(true);
                }
            }
            let preview = ui.add_enabled(blocked.is_none(), egui::Button::new(t!("Vorschau")).min_size(size)).tip(&Tip::new(t!("Vorschau"), t!("Zeigt das fertig gefräste Material sofort")).when_disabled(blocked.clone().unwrap_or_default()));
            self.control_rects.insert("milling.preview", preview.rect);
            if preview.clicked() {
                self.start_preview(false);
            }
            let export = ui.add(egui::Button::new(t!("G-Code…")).min_size(size)).tip(&Tip::new(t!("G-Code…"), t!("Speichert die Werkzeugwege als G-Code für die Maschine")));
            self.control_rects.insert("milling.export", export.rect);
            // WHY a badge of its own: a disabled button can't be clicked, this says why and leads
            // to what is to be mended
            if blocked.is_some() && crate::widgets::issue_badge::show_all(ui, simulate.rect.right_top() + Vec2::new(-2.0, 2.0), &self.issues, ui.id().with("sim_issues")) {
                self.open_issues(None);
            }
            if export.clicked() {
                self.export_dialog = true;
            }
        });
        if self.sim.is_some() {
            ui.horizontal(|ui| {
                if ui.button("↺").tip(&Tip::new(t!("Material zurücksetzen"), t!("Die Simulation verwerfen: Das Material der Vorschau ist wieder unberührt."))).clicked() {
                    self.sim = None;
                }
                ui.label(egui::RichText::new(t!("Material zurücksetzen")).small().color(muted()));
            });
        }
        // "Preview Type": which toolpaths are simulated
        ui.horizontal_wrapped(|ui| {
            use crate::app::PreviewScope;
            for (scope, name) in [(PreviewScope::All, t!("Alle")), (PreviewScope::Visible, t!("Sichtbare"))] {
                ui.radio_value(&mut self.preview_scope, scope, name);
            }
        })
        .response
        .tip(&Tip::new(t!("Vorschau"), t!("Welche Werkzeugwege simuliert werden: alle oder nur die sichtbaren")));
        // the sliders take all the width that is left beside their labels
        const LABEL: f32 = 84.0;
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(LABEL, 18.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.set_min_width(LABEL);
                ui.label(t!("Tempo"))
            });
            ui.spacing_mut().slider_width = ui.available_width().max(60.0);
            // both sliders run from 0 to 100; the value behind is spread logarithmically
            // the middle is real time (1x); the ends are a sixtieth and sixty times that
            let (lo, hi) = (crate::app::SIM_RATE_MIN, crate::app::SIM_RATE_MAX);
            let mut pos = to_slider(self.sim_rate, lo, hi);
            if ui.add(egui::Slider::new(&mut pos, 0.0..=100.0).integer().show_value(false)).tip(&Tip::new(t!("Tempo"), t!("%{x}× (Echtzeit: 1×)", x = format!("{:.2}", from_slider(pos, lo, hi))))).changed() {
                self.sim_rate = if (pos - 50.0).abs() < 2.0 { 1.0 } else { from_slider(pos, lo, hi) };
            }
        });
        // the simulation quality, in grid points per mm; called "Darstellung" here,
        // because "Qualität" sounds like the quality of the toolpaths, and this only sets how
        // finely the material is drawn in the preview
        let spacing = sim::grid_spacing(self.doc.job.width, self.doc.job.height, self.sim_quality);
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(LABEL, 18.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.set_min_width(LABEL);
                ui.label(t!("Darstellung"))
            });
            ui.spacing_mut().slider_width = ui.available_width().max(60.0);
            let mut pos = to_slider(self.sim_quality, 1.0, sim::SIMULATION_QUALITY_MAX);
            if ui.add(egui::Slider::new(&mut pos, 0.0..=100.0).integer().show_value(false))
                .tip(&Tip::new(t!("Darstellung"), t!("%{pos} %\nWie fein das Material in der Vorschau gezeichnet wird (ändert nicht die Werkzeugwege)\n%{ppm} Punkte je mm · Raster %{spacing} mm", pos = format!("{pos:.0}"), ppm = (self.sim_quality * 10.0).round() / 10.0, spacing = format!("{spacing:.2}"))))
                .changed()
            {
                self.sim_quality = from_slider(pos, 1.0, sim::SIMULATION_QUALITY_MAX);
            }
        });
        // the ends of the "Preview quality" slider: "Faster" and "Quality", one under each end
        ui.horizontal(|ui| {
            ui.add_space(LABEL + ui.spacing().item_spacing.x);
            let width = ui.available_width();
            ui.allocate_ui_with_layout(Vec2::new(width, 12.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.label(egui::RichText::new(t!("schneller")).small().color(muted()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(t!("genauer")).small().color(muted()));
                });
            });
        });
        let resp = ui.checkbox(&mut self.paths_in_3d, t!("G-Code-Fahrt einblenden"))
            .tip(&Tip::new(t!("G-Code-Fahrt einblenden"), t!("Zeigt die Fahrt des Fräsers: in 2D als Band in Werkzeugfarbe und Fräserbreite (beim V-Fräser nach Tiefe), in 3D so, wie der Postprozessor sie schreibt (Eilgang gestrichelt, Eintauchen gelb). So sieht man, wo der Fräser fährt und welche Konturen er berührt.")));
        // where the toggle is, for the gcode_motion command to click it with the visible mouse
        self.control_rects.insert("milling.gcode_motion", resp.rect);
    }

    /// The toolpath list: hide/show all, then one row per toolpath with its eye, colour, name
    /// and time; ordering and deleting appear on the row under the pointer.
    /// The milling time of what is shown, a small read-only line at the end of the list.
    fn time_note(&self, ui: &mut egui::Ui) {
        if self.doc.toolpaths.is_empty() {
            return;
        }
        let total: f64 = self.doc.toolpaths.iter().filter(|t| t.visible).map(|t| t.stats().minutes).sum();
        ui.add_space(4.0);
        ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 16.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(egui::RichText::new(t!("Σ Fräszeit (sichtbar) %{time}", time = fmt_time(total))).small().color(muted()))
                .tip(&Tip::new(t!("Fräszeit"), t!("Gesamte Fräszeit der sichtbaren Werkzeugwege: %{minutes} Minuten", minutes = format!("{total:.2}"))));
        });
    }

    /// The rows of the toolpaths that cut at least one of the selected shapes.
    pub(in crate::app) fn toolpaths_of_selection(&self) -> Vec<usize> {
        if self.edit.selection.is_empty() {
            return Vec::new();
        }
        (0..self.doc.toolpaths.len()).filter(|&i| self.doc.toolpaths[i].shape_ids.iter().any(|id| self.edit.selection.contains(id))).collect()
    }

    fn toolpath_list(&mut self, ui: &mut egui::Ui) {
        let all_hidden = self.doc.toolpaths.iter().all(|t| !t.visible);
        let label = if all_hidden { t!("Alle einblenden") } else { t!("Alle ausblenden") };
        ui.horizontal(|ui| {
            if eye(ui, !all_hidden, &label).clicked() {
                for t in &mut self.doc.toolpaths {
                    t.visible = all_hidden;
                }
                self.sim = None;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let again = ui.small_button("↻").tip(&Tip::new(t!("Alle Werkzeugpfade neu berechnen"), ""));
                self.control_rects.insert("milling.recompute", again.rect);
                if again.clicked() {
                    self.recompute_all();
                }
            });
        });
        if self.doc.toolpaths.is_empty() {
            ui.label(egui::RichText::new(t!("Noch keine Werkzeugpfade.")).color(muted()));
            return;
        }
        let (mut remove, mut edit) = (None, None);
        let mut select_shapes: Option<(Vec<Guid>, Vec<cnc_core::toolpath::Part>)> = None;
        let mut pick_row: Option<usize> = None;
        let mut rows: Vec<Rect> = Vec::new();
        let mut hovered_row = None;
        let mut grips: Vec<Rect> = Vec::new();
        let mut drag_started = None;
        let dragging = self.tp_drag;
        // a small entry above the first toolpath and wherever the tool changes: from here on this tool cuts
        let tool_entries = crate::toolgroups::headers(&self.doc.toolpaths.iter().map(|t| &t.tool).collect::<Vec<_>>());
        // the toolpaths that cut the selected shapes light up, as the operations of a selected body
        // do in Fusion 360; the list scrolls to the first of them when the selection changed
        let related_rows = self.toolpaths_of_selection();
        let selection_changed = self.tp_scrolled_for != self.edit.selection;
        // while the compute queue works (or has work waiting), every row's moves may be about to change
        let bg_computing = self.recalc.busy();
        let tp_colors: Vec<Color32> = self.doc.toolpaths.iter().map(|tp| self.tp_layer_color(tp)).collect();
        let mut scrolled = false;
        // a toolpath shown or hidden, as an undo step once the list is drawn (it is borrowed here)
        let mut eye_clicked = None;
        let mut show_problems = None;
        let issues = std::mem::take(&mut self.issues);
        for (i, tp) in self.doc.toolpaths.iter_mut().enumerate() {
            if tool_entries[i] {
                ui.horizontal(|ui| {
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(t!("Werkzeug: %{name}", name = crate::tools::shown_name(&tp.tool.name))).small().strong().color(muted()))
                        .tip(&Tip::new(t!("Werkzeugwechsel"), t!("Ab hier fräst dieses Werkzeug, bis ein anderes eingetragen ist. Beim Speichern lässt sich je Werkzeug eine eigene Datei schreiben.")));
                });
            }
            let active = self.editor.as_ref().is_some_and(|e| e.index == Some(i));
            let related = related_rows.contains(&i);
            // every row has the same frame, so the one that lights up does not change the layout
            let frame = egui::Frame::none()
                .fill(if active || self.tp_selected == Some(i) { crate::theme::row_active() } else { crate::theme::row() })
                .stroke(Stroke::new(1.5_f32, if related { ACCENT } else { Color32::TRANSPARENT }))
                .rounding(4.0)
                .inner_margin(egui::Margin::symmetric(4.5, 1.5));
            let row = frame.show(ui, |ui| {
                ui.horizontal(|ui| {
                    // the grip: drag it to put this toolpath somewhere else in the list; it lights up
                    // when the toolpath cuts a selected shape
                    let (grip, grip_resp) = ui.allocate_exact_size(Vec2::new(10.0, 18.0), Sense::drag());
                    if related {
                        ui.painter().rect_filled(grip.expand(4.0), 7.0, ACCENT.gamma_multiply(0.22));
                        ui.painter().rect_filled(grip, 4.0, ACCENT);
                    }
                    let tone = if related {
                        crate::theme::INK
                    } else if grip_resp.hovered() || dragging == Some(i) {
                        ink()
                    } else {
                        crate::theme::grip()
                    };
                    for dx in [-2.0, 2.0] {
                        for dy in [-5.0, 0.0, 5.0] {
                            ui.painter().circle_filled(grip.center() + Vec2::new(dx, dy), 1.2, tone);
                        }
                    }
                    if grip_resp.hovered() || dragging == Some(i) {
                        ui.ctx().set_cursor_icon(if dragging == Some(i) { egui::CursorIcon::Grabbing } else { egui::CursorIcon::Grab });
                    }
                    if grip_resp.drag_started() {
                        drag_started = Some(i);
                    }
                    grips.push(grip);
                    if eye(ui, tp.visible, "").clicked() {
                        eye_clicked = Some(i);
                    }
                    let minutes = tp.stats().minutes;
                    let tip = Tip::new(tp.name.clone(), t!("%{kind}: Start %{start}, Schnitt %{cut}\nGesamte Fräszeit: %{minutes} Minuten (%{time})\nDoppelklick: bearbeiten", kind = tp.strategy.label(), start = shape_edit::units::len(tp.start_depth), cut = shape_edit::units::len(tp.cut_depth), minutes = format!("{minutes:.2}"), time = fmt_time(minutes)));
                    let (sq, sq_resp) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                    let sq_col = tp_colors[i];
                    ui.painter().rect_filled(sq, 2.0, sq_col);
                    sq_resp.tip(&tip);
                    // what the toolpath does, as the little slab of the operation's button
                    let (pic, pic_resp) = ui.allocate_exact_size(Vec2::new(22.0, 18.0), Sense::hover());
                    crate::app::icons::operation_icon(ui.painter(), pic.center(), &tp.strategy, 22.0);
                    pic_resp.tip(&tip);
                    // what is wrong with it: a red badge on its picture with how many; the pointer on
                    // it names them, a click opens them in a window
                    if crate::widgets::issue_badge::show(ui, pic.right_top() + Vec2::new(-1.0, 3.0), &issues, &cnc_core::issues::Subject::Toolpath(i), ui.id().with(("tp_issues", i))) {
                        show_problems = Some(i);
                    }
                    // WHY the whole row and the right end first: a long name took all the width,
                    // the buttons were left a sliver on the right and vanished as soon as the
                    // pointer moved onto the name (and the pencil with them)
                    let row_hovered = ui.rect_contains_pointer(ui.max_rect());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if row_hovered {
                            if ui.small_button("🗑").tip(&Tip::new(t!("Löschen"), "")).clicked() {
                                remove = Some(i);
                            }
                            let edit_btn = ui.add(egui::Button::new("").small().min_size(Vec2::new(24.0, 20.0)));
                            if edit_btn.clicked() {
                                edit = Some(i);
                            }
                            draw_pencil(ui.painter(), edit_btn.rect.center(), if edit_btn.hovered() { ink() } else { muted() });
                            edit_btn.tip(&Tip::new(t!("Bearbeiten"), ""));
                        }
                        let computing_this = bg_computing;
                        if computing_this {
                            let (rect, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                            let c = rect.center();
                            let r = 5.0;
                            let t = ui.input(|inp| inp.time) as f32;
                            let start = t * 4.0;
                            let n = 12;
                            for k in 0..n {
                                let a = start + k as f32 * std::f32::consts::TAU / n as f32;
                                let alpha = (k as f32 / n as f32).powi(2);
                                let p = c + Vec2::new(a.cos(), -a.sin()) * r;
                                ui.painter().circle_filled(p, 1.2, ACCENT.gamma_multiply(alpha));
                            }
                        } else {
                            ui.label(egui::RichText::new(fmt_time(tp.stats().minutes)).small().color(muted()));
                        }
                        // the name gets what is left, cut short with … when it doesn't fit
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            let name = ui.add(egui::Label::new(egui::RichText::new(&tp.name).italics().color(ink())).sense(Sense::click()).truncate()).tip(&tip);
                            if name.double_clicked() {
                                edit = Some(i);
                            } else if name.clicked() {
                                // one click shows what the path cuts, and makes it "the selected toolpath"
                                select_shapes = Some((tp.shape_ids.clone(), tp.parts.clone()));
                                pick_row = Some(i);
                            }
                        });
                    });
                });
            });
            rows.push(row.response.rect);
            if ui.rect_contains_pointer(row.response.rect) {
                hovered_row = Some(i);
            }
            if related && selection_changed && !scrolled && !ui.is_rect_visible(row.response.rect) {
                ui.scroll_to_rect(row.response.rect, Some(egui::Align::Center));
                scrolled = true;
            }
        }
        self.tp_hovered = hovered_row;
        self.issues = issues;
        if let Some(i) = show_problems {
            self.open_issues(Some(cnc_core::issues::Subject::Toolpath(i)));
        }
        if let Some(i) = eye_clicked {
            self.change(|doc| doc.toolpaths[i].visible = !doc.toolpaths[i].visible);
        }
        self.tp_scrolled_for = self.edit.selection.clone();
        self.tp_grips = grips;
        if drag_started.is_some() {
            self.tp_drag = drag_started;
        }
        // while dragging: a line where it would land; when the button is let go, it lands there
        if let Some(from) = self.tp_drag {
            let pointer = ui.input(|i| i.pointer.hover_pos().or(i.pointer.latest_pos()));
            let to = pointer.map_or(from, |p| rows.iter().filter(|r| r.center().y < p.y).count());
            if let (Some(first), Some(last)) = (rows.first(), rows.last()) {
                let y = if to == 0 { first.top() - 2.0 } else if to >= rows.len() { last.bottom() + 2.0 } else { (rows[to - 1].bottom() + rows[to].top()) / 2.0 };
                ui.painter().line_segment([Pos2::new(first.left(), y), Pos2::new(first.right(), y)], Stroke::new(2.5_f32, crate::theme::ACCENT_DEEP));
            }
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            if !ui.input(|i| i.pointer.primary_down()) {
                self.tp_drag = None;
                // the toolpath goes before row `to` (counted before it was taken out)
                let target = if to > from { to - 1 } else { to };
                if target != from && from < self.doc.toolpaths.len() {
                    self.change(|doc| {
                        let tp = doc.toolpaths.remove(from);
                        doc.toolpaths.insert(target.min(doc.toolpaths.len()), tp);
                    });
                    if let Some(ed) = &mut self.editor {
                        if let Some(k) = ed.index {
                            ed.index = Some(if k == from {
                                target
                            } else {
                                let after_removal = if k > from { k - 1 } else { k };
                                if after_removal >= target { after_removal + 1 } else { after_removal }
                            });
                        }
                    }
                    self.sim = None;
                    self.tp_selected = None;
                }
            } else {
                ui.ctx().request_repaint();
            }
        }
        if pick_row.is_some() {
            self.tp_selected = pick_row;
        }
        if let Some((ids, parts)) = select_shapes {
            self.parts = parts;
            self.edit.selection = ids;
            self.edit.retain_existing(&self.doc.shapes);
        }
        if let Some(i) = remove {
            self.tp_selected = None;
            self.change(|doc| drop((i < doc.toolpaths.len()).then(|| doc.toolpaths.remove(i))));
            self.editor = None;
            self.sim = None;
        }
        if let Some(i) = edit {
            let tp = self.doc.toolpaths[i].clone();
            let kind = match tp.strategy {
                Strategy::Pocket { .. } => "pocket",
                Strategy::Drill => "drill",
                Strategy::VCarve { .. } => "vcarve",
                Strategy::Slot { .. } => "slot",
                Strategy::Profile { .. } => "profile",
            };
            self.edit.selection = tp.shape_ids.clone();
            self.parts = tp.parts.clone();
            self.editor = Some(Editor::new(tp, Some(i), kind));
        }
    }
}

/// The `control_rects` key for an operation button of a given strategy kind ("profile" →
/// "op.profile"), so add_toolpath can find and click it.
pub(in crate::app) fn op_control(kind: &str) -> &'static str {
    match kind {
        "cutout" => "op.cutout",
        "profile" => "op.profile",
        "pocket" => "op.pocket",
        "slot" => "op.slot",
        "drill" => "op.drill",
        "vcarve" => "op.vcarve",
        _ => "op.profile",
    }
}
