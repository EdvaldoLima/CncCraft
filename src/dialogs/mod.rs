//! Every dialog of the program, each in its own file here, and what they all share so they look
//! alike: the window itself (no system title bar, the same frame and margins), the header at its
//! top (the program's icon at the top left, the title beside it, left-aligned, the close button
//! at the right, a line below), the titled groups of fields and the
//! row of buttons that ends a dialog.
//!
//! The folder belongs to the `app` module (included from there), so the dialogs reach the
//! program's state like the rest of the interface.

mod about;
mod dxf_import;
pub(in crate::app) use dxf_import::DxfAsk;
mod export;
mod export_toolpaths;
mod import_missing;
mod plugins_missing;
pub(in crate::app) use plugins_missing::PluginsMissing;
mod job;
mod layer;
mod materials;
mod new_variable;
mod open_failed;
mod paste_refused;
mod recovery;
mod problems;
mod postprocessor;
pub(in crate::app) mod shortcuts;
mod tools;
mod toolpath;
mod unsaved_changes;
mod update;
mod variables;

pub(in crate::app) use export::ExportScope;

use crate::theme::{hairline, ink, muted, panel, surface};
use egui::{Id, Stroke, Vec2};
use std::hash::Hash;
use crate::app::tooltip::{Tip, WithTip};

/// The size of the icon in the header (points).
const ICON: f32 = 22.0;

/// A dialog window with the shared look; the caller adds its place (anchor, position), size and
/// order, and starts its contents with [`header`].
pub(in crate::app) fn window(id: impl Hash, ctx: &egui::Context) -> egui::Window<'static> {
    let id = Id::new(id);
    let on_top = opened(ctx, id);
    egui::Window::new("")
        .id(id)
        // WHY: a dialog stack works like modal windows: only the top one can be used, the ones
        // below are greyed out until it closes (the export dialog under its post-processor manager)
        .enabled(on_top)
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .frame(egui::Frame::window(&ctx.style()).fill(panel()).inner_margin(egui::Margin::symmetric(18.0, 14.0)))
}

/// The dialogs on screen, the newest last, and the ones built in the running frame.
// WHY: egui has no modal windows, so the app keeps this list itself: while it is not empty, no key
// reaches the drawing (Delete, ⌘Z, arrows …), and Esc closes only the dialog on top.
#[derive(Clone, Default)]
struct OpenDialogs {
    stack: Vec<Id>,
    built: Vec<Id>,
}

fn open_dialogs_id() -> Id {
    Id::new("cnccraft_open_dialogs")
}

/// A dialog is being built in this frame: it joins the list (at the top when it is new).
/// Returns whether it is the top one.
fn opened(ctx: &egui::Context, id: Id) -> bool {
    ctx.data_mut(|d| {
        let open = d.get_temp_mut_or_default::<OpenDialogs>(open_dialogs_id());
        if !open.stack.contains(&id) {
            open.stack.push(id);
        }
        open.built.push(id);
        open.stack.last() == Some(&id)
    })
}

/// Call once at the start of every frame, before keys are handled and dialogs are drawn: what was
/// not built in the last frame is closed and leaves the list.
pub(in crate::app) fn begin_frame(ctx: &egui::Context) {
    ctx.data_mut(|d| {
        let open = d.get_temp_mut_or_default::<OpenDialogs>(open_dialogs_id());
        let built = std::mem::take(&mut open.built);
        open.stack.retain(|id| built.contains(id));
    });
}

/// Some dialog was on screen in the last frame: the main window gets no keys then.
pub(in crate::app) fn any_open(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<OpenDialogs>(open_dialogs_id()).is_some_and(|o| !o.stack.is_empty()))
}

/// The dialog with this id is the top one of the stack (nothing was opened over it).
pub(in crate::app) fn is_top(ctx: &egui::Context, id: Id) -> bool {
    ctx.data(|d| d.get_temp::<OpenDialogs>(open_dialogs_id()).and_then(|o| o.stack.last().copied())) == Some(id)
}

/// Esc was pressed for the dialog this `ui` belongs to: it is the top one and no pop-up list is
/// open in it (Esc closes that list first). The key is used up, so the dialog below stays.
fn esc_closes(ui: &egui::Ui) -> bool {
    let id = ui.layer_id().id;
    let ctx = ui.ctx();
    let top = ctx.data(|d| d.get_temp::<OpenDialogs>(open_dialogs_id()).and_then(|o| o.stack.last().copied()));
    if top != Some(id) {
        return false;
    }
    // WHY: a click on a greyed dialog below would bring it to the front over the top one
    ctx.move_to_top(ui.layer_id());
    !ctx.memory(|m| m.any_popup_open()) && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
}

/// The header was closed: the dialog leaves the list at once, so the next Esc already reaches the
/// one below (it joins again if it stays open after all).
fn closing(ui: &egui::Ui, close: bool) -> bool {
    if close {
        let id = ui.layer_id().id;
        ui.ctx().data_mut(|d| d.get_temp_mut_or_default::<OpenDialogs>(open_dialogs_id()).stack.retain(|o| *o != id));
    }
    close
}

/// The header every dialog starts with, always with its close button; returns whether that was
/// clicked or Esc was pressed (the dialog then does what its cancel or close button does).
pub(in crate::app) fn header(ui: &mut egui::Ui, title: &str) -> bool {
    let esc = esc_closes(ui);
    header_keeping_esc(ui, title) || closing(ui, esc)
}

/// Like [`header`], but Esc is left to the dialog (it closes a suggestion list of its own first).
pub(in crate::app) fn header_keeping_esc(ui: &mut egui::Ui, title: &str) -> bool {
    let mut close = false;
    let icon = app_icon(ui.ctx());
    ui.horizontal(|ui| {
        ui.add(egui::Image::new((icon.id(), Vec2::splat(ICON))));
        ui.add_space(4.0);
        ui.label(egui::RichText::new(title).size(15.0).strong().color(ink()));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if close_button(ui).tip(&Tip::new(t!("Schließen"), "")).clicked() {
                close = true;
            }
        });
    });
    ui.add_space(4.0);
    ui.separator();
    ui.add_space(4.0);
    closing(ui, close)
}

/// Like [`header`], but with the toolpath's own operation icon at the left instead of the app icon,
/// so the editor shows which kind of toolpath it edits (Profil, Tasche, Nut …).
pub(in crate::app) fn header_with_strategy(ui: &mut egui::Ui, title: &str, strategy: &crate::toolpath::Strategy) -> bool {
    let mut close = esc_closes(ui);
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(ICON), egui::Sense::hover());
        crate::app::icons::operation_icon(ui.painter(), rect.center(), strategy, ICON);
        ui.add_space(4.0);
        ui.label(egui::RichText::new(title).size(15.0).strong().color(ink()));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if close_button(ui).tip(&Tip::new(t!("Schließen"), "")).clicked() {
                close = true;
            }
        });
    });
    ui.add_space(4.0);
    ui.separator();
    ui.add_space(4.0);
    closing(ui, close)
}

/// The close button of the header: a drawn cross (the font has no "✕"), darker under the pointer.
pub(in crate::app) fn close_button(ui: &mut egui::Ui) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(ICON), egui::Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(rect, 4.0, ui.visuals().widgets.hovered.weak_bg_fill);
    }
    let colour = if response.hovered() { ink() } else { muted() };
    let r = rect.shrink(6.0);
    let stroke = Stroke::new(1.6_f32, colour);
    ui.painter().line_segment([r.left_top(), r.right_bottom()], stroke);
    ui.painter().line_segment([r.right_top(), r.left_bottom()], stroke);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A titled group of fields in a dialog: the title, then a white panel with a hairline border.
pub(in crate::app) fn dialog_group(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(4.0);
    ui.label(egui::RichText::new(title).strong().size(13.0).color(ink()));
    ui.add_space(3.0);
    egui::Frame::none().fill(surface()).stroke(Stroke::new(1.0_f32, hairline())).rounding(5.0).inner_margin(egui::Margin::symmetric(12.0, 10.0)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui);
    });
    ui.add_space(6.0);
}

/// The button row that ends every dialog: a line above it and the buttons at the right end, the
/// main one outermost (so it is added first).
pub(crate) fn dialog_buttons(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(2.0);
    ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 30.0), egui::Layout::right_to_left(egui::Align::Center), add);
}

/// The program's icon as a texture, made once and kept for every later dialog.
pub(in crate::app) fn app_icon(ctx: &egui::Context) -> egui::TextureHandle {
    let id = Id::new("dialog_header_app_icon");
    if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return t;
    }
    const SIZE: u32 = 64;
    let image = egui::ColorImage::from_rgba_unmultiplied([SIZE as usize; 2], &crate::appicon::rgba(SIZE));
    let t = ctx.load_texture("dialog_header_app_icon", image, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One frame: the given keys pressed, the named dialogs drawn (in this order, each a header);
    /// returns which of them asked to close.
    fn frame(ctx: &egui::Context, keys: &[egui::Key], dialogs: &[&str]) -> Vec<bool> {
        let events = keys.iter().map(|&key| egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE }).collect();
        let mut closed = vec![];
        let _ = ctx.run(egui::RawInput { events, ..Default::default() }, |ctx| {
            begin_frame(ctx);
            for name in dialogs {
                window(*name, ctx).show(ctx, |ui| closed.push(header(ui, name)));
            }
        });
        closed
    }

    #[test]
    fn an_open_dialog_is_known_until_it_is_no_longer_drawn() {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx, false);
        frame(&ctx, &[], &[]);
        assert!(!any_open(&ctx));
        frame(&ctx, &[], &["toolpath"]);
        assert!(any_open(&ctx), "the drawing must not get keys while the dialog is open");
        frame(&ctx, &[], &[]);
        frame(&ctx, &[], &[]);
        assert!(!any_open(&ctx));
    }

    #[test]
    fn only_the_dialog_on_top_can_be_used() {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx, false);
        let enabled = |names: &[&str]| {
            let mut out = vec![];
            let _ = ctx.run(egui::RawInput::default(), |ctx| {
                begin_frame(ctx);
                for name in names {
                    window(*name, ctx).show(ctx, |ui| out.push(ui.is_enabled()));
                }
            });
            out
        };
        // a new window is invisible in its first frame (egui measures it), and disabled there
        enabled(&["export"]);
        assert_eq!(enabled(&["export"]), [true]);
        enabled(&["export", "postprocessor"]);
        assert_eq!(enabled(&["export", "postprocessor"]), [false, true], "the export dialog waits for the manager");
        enabled(&["export"]);
        assert_eq!(enabled(&["export"]), [true], "and is usable again once it is closed");
    }

    #[test]
    fn esc_closes_only_the_dialog_on_top() {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx, false);
        frame(&ctx, &[], &["export"]);
        frame(&ctx, &[], &["export", "postprocessor"]);
        assert_eq!(frame(&ctx, &[egui::Key::Escape], &["export", "postprocessor"]), [false, true]);
        assert_eq!(frame(&ctx, &[egui::Key::Escape], &["export"]), [true]);
        assert_eq!(frame(&ctx, &[], &["export"]), [false], "no key, nothing closes");
    }
}
