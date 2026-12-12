//! The scan window: its own OS window (as the script window), so it can be moved beside the
//! drawing and made large; the camera picture grows with it. Where the system has no separate
//! windows, a movable window inside the main one.
//!
//! It goes in two steps ([`Step`]): what it is for, with the calibration sheet to open and a
//! picture of how it is set up; and the scan itself. Every button is in the bar at the bottom.
//! The camera starts only for the scan (and so the system's question whether the program may use
//! it comes only then).

use super::{illustration, preview};
use super::preview::Aim;
use super::worker::{inner_of, Seen, Worker, PER_MM};
use crate::app::tooltip::{Tip, WithTip};
use crate::camera::{CameraFeed, FeedState, Purpose};
use crate::theme::{ink, muted};
use cnc_vision::outline::{self, Outline, Settings};
use cnc_vision::{sheet, Gray, Mm};
use egui::{Color32, Pos2, Rect, Sense, Stroke, Vec2};
use std::sync::Arc;

/// How many pictures "Erfassen" takes the mean of.
const STILL_OF: usize = 5;
/// The window's least size, and how much smaller than the main window it opens when that is larger.
const LEAST: Vec2 = Vec2::new(800.0, 660.0);
const SMALLER: f32 = 50.0;
/// The width of the column of settings beside the picture.
const SIDE: f32 = 260.0;

/// What the person asked for in the window this frame.
pub enum Asked {
    Nothing,
    Close,
    /// Show the calibration sheet, to be printed.
    ShowSheet,
    /// Put the outline into the drawing.
    Take(Taken),
}

/// The outline to be put into the drawing.
pub struct Taken {
    /// As it is to be in the drawing ([`Outline::for_drawing`]): turned, without the holes taken out.
    pub drawing: Outline,
    /// To be kept as a plugin: its name and key.
    pub plugin: Option<(String, String)>,
}

/// The step the window is at.
#[derive(Clone, Copy, PartialEq, Eq)]
// WHY three steps, each with only its own controls: what the person sets at a time is what
// matters then (the camera and the threshold while looking, the shape on the still), so nothing
// is there to be turned that does nothing yet, or no more.
enum Step {
    /// What it is for and how it goes, the sheet to open, a picture of the set-up.
    Intro,
    /// The camera's live picture and the outline found on it: the camera and the threshold.
    Preview,
    /// The still: the outline made clean (area, smoothing, turn, simplifying), and saving it.
    Post,
}

/// A picture of the sheet drawn straight, with its number (a new picture, a new number).
#[derive(Clone)]
struct Shot {
    number: u64,
    gray: Arc<Gray>,
}

/// The open scan window.
pub struct ScanWindow {
    /// Where it opens and how large: over the main window, a little smaller (see [`placement`]).
    place: (Option<Pos2>, Vec2),
    step: Step,
    cameras: Vec<String>,
    camera: u32,
    /// The camera chosen last for each set of cameras: the one to start with, kept anew on a change.
    choices: super::CameraChoices,
    /// The camera, from the scan step on.
    feed: Option<CameraFeed>,
    worker: Worker,
    /// The number of the last camera picture handed to the worker.
    sent: u64,
    /// The latest result: the sheet drawn straight, how many tags were seen, mm per camera pixel.
    flat: Option<(Shot, usize, f64)>,
    /// "Erfassen": the pictures gathered so far, then the still (their mean).
    gathering: Option<Vec<Arc<Gray>>>,
    still: Option<Shot>,
    /// How many pictures of the sheet came so far: each gets the next number.
    shots: u64,
    settings: Settings,
    /// How far the picture is turned, and the outline traced on it with it (degrees, clockwise as
    /// the sheet is seen, about the sheet's middle).
    turn: f64,
    /// Points (sheet mm, the picture unturned) of the holes taken out: a hole with one of them
    /// in it is left out. Points, not hole numbers: a slider moved finds the holes anew.
    removed: Vec<Mm>,
    /// Points (sheet mm, the picture unturned) of the joints of the simplified outline taken out
    /// with a right click: the joint nearest each is left out ([`cnc_tracecraft::simplify_dropping`]).
    dropped: Vec<Mm>,
    /// The outline traced, and what it was traced from (the picture's number, the settings, the turn).
    traced: Option<Outline>,
    traced_from: Option<(u64, Settings, f64)>,
    /// How the outline is made of straight lines and arcs on the still ([`cnc_tracecraft`]).
    simplify: cnc_tracecraft::Settings,
    /// The traced outline simplified, and what simplifying made of it; with what it was made from
    /// (the trace's, the simplifying's settings, the points of the holes taken out).
    shaped: Option<(Outline, Simple)>,
    shaped_from: Option<((u64, Settings, f64), cnc_tracecraft::Settings, Vec<Mm>, Vec<Mm>)>,
    as_plugin: bool,
    name: String,
    /// The plugin's name field was left empty: it says it is needed until something is typed.
    name_missed: bool,
    texture: Option<(egui::TextureHandle, u64)>,
    camera_texture: Option<(egui::TextureHandle, u64)>,
    /// How far the picture is zoomed in and moved.
    view: preview::View,
}

impl ScanWindow {
    /// Open the window, at its first step.
    pub fn new(ctx: &egui::Context, choices: super::CameraChoices) -> ScanWindow {
        ScanWindow {
            place: placement(ctx),
            step: Step::Intro,
            cameras: Vec::new(),
            camera: 0,
            choices,
            feed: None,
            worker: Worker::start(ctx.clone()),
            sent: 0,
            flat: None,
            gathering: None,
            still: None,
            shots: 0,
            settings: Settings::default(),
            turn: 0.0,
            removed: Vec::new(),
            dropped: Vec::new(),
            traced: None,
            traced_from: None,
            simplify: cnc_tracecraft::Settings::default(),
            shaped: None,
            shaped_from: None,
            as_plugin: false,
            name: String::new(),
            name_missed: false,
            texture: None,
            camera_texture: None,
            view: preview::View::default(),
        }
    }

    /// The window, for one frame. `can_save_plugins` says whether there is a plugin folder,
    /// `has_plugin` whether a plugin of a key is in it.
    pub fn show(&mut self, ctx: &egui::Context, can_save_plugins: bool, has_plugin: &dyn Fn(&str) -> bool) -> Asked {
        self.pump();
        let title = t!("Kontur scannen");
        let (at, size) = self.place;
        let mut builder = egui::ViewportBuilder::default().with_title(&title).with_inner_size(size).with_min_inner_size([620.0, 480.0]);
        if let Some(at) = at {
            builder = builder.with_position(at);
        }
        let mut asked = Asked::Nothing;
        ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("scan_window"), builder, |ctx, class| {
            let frame = egui::Frame::central_panel(&ctx.style()).fill(crate::theme::panel()).inner_margin(egui::Margin::same(20.0));
            if class == egui::ViewportClass::Embedded {
                let mut open = true;
                egui::Window::new(&title).id(egui::Id::new("scan_window_embedded")).open(&mut open).resizable(true).default_size(size).frame(frame).show(ctx, |ui| asked = self.body(ui, can_save_plugins, has_plugin));
                if !open {
                    asked = Asked::Close;
                }
            } else {
                egui::CentralPanel::default().frame(frame).show(ctx, |ui| asked = self.body(ui, can_save_plugins, has_plugin));
                if ctx.input(|i| i.viewport().close_requested()) {
                    asked = Asked::Close;
                }
            }
        });
        asked
    }

    /// What the camera is doing (starting, while there is none yet).
    fn feed_state(&self) -> FeedState {
        self.feed.as_ref().map_or(FeedState::Starting, CameraFeed::state)
    }

    /// The camera chosen for each set of cameras, with the person's choices in this window.
    pub fn camera_choices(&self) -> &super::CameraChoices {
        &self.choices
    }

    /// On to the preview: the camera starts.
    fn start_scan(&mut self, ctx: &egui::Context) {
        self.step = Step::Preview;
        if self.feed.is_none() {
            self.cameras = crate::camera::camera_names();
            self.camera = self.choices.pick(&self.cameras).unwrap_or(0) as u32;
            self.feed = Some(CameraFeed::start(ctx.clone(), self.camera, Purpose::Scan));
        }
    }

    /// The picture of the sheet the outline is traced on: the still once taken, else the latest.
    fn picture(&self) -> Option<&Shot> {
        self.still.as_ref().or(self.flat.as_ref().map(|f| &f.0))
    }

    /// `gray` as the next picture.
    fn shot(&mut self, gray: Arc<Gray>) -> Shot {
        self.shots += 1;
        Shot { number: self.shots, gray }
    }

    /// Hand the camera's newest picture to the worker, and take what it found.
    fn pump(&mut self) {
        for seen in self.worker.results() {
            match seen {
                Seen::Sheet { flat, tags, mm_per_pixel } => {
                    if let Some(g) = &mut self.gathering {
                        g.push(flat.clone());
                        if g.len() >= STILL_OF {
                            let still = Arc::new(mean(g));
                            self.gathering = None;
                            self.still = Some(self.shot(still));
                            self.step = Step::Post;
                        }
                    }
                    let shot = self.shot(flat);
                    self.flat = Some((shot, tags, mm_per_pixel));
                }
                Seen::NoSheet => self.flat = None,
            }
        }
        if let FeedState::Live { picture, number } = self.feed_state() {
            if number != self.sent && self.still.is_none() && self.worker.offer(picture) {
                self.sent = number;
            }
        }
    }

    /// The outline as it is taken: traced anew on the turned picture when its picture, a slider or
    /// the turn changed, without the holes taken out.
    fn outline(&mut self) -> Option<Outline> {
        let picture = self.picture()?.clone();
        let from = (picture.number, self.settings, self.turn);
        if self.traced_from != Some(from) {
            // WHY the picture is turned and not the outline: the person sees what is traced, the
            // tags turning with it, and the outline comes straight from what is shown. Only the
            // inner area is turned, so no tag is turned into where the outline is looked for.
            let mut flat = inner_of(&picture.gray);
            if self.turn != 0.0 {
                flat = flat.turned([flat.width as f64 / 2.0, flat.height as f64 / 2.0], self.turn);
            }
            self.traced = outline::trace(&flat, sheet::inner().0, PER_MM, &self.settings);
            self.traced_from = Some(from);
        }
        // WHY a step of its own after the trace, on the outline alone: off, everything is as it
        // was; on, only the shape changes, and what takes it (holes, edges, the plugin) works on
        // it as on any outline
        if self.step == Step::Post {
            let s = self.simplify;
            let removed = self.removed_turned();
            let dropped = self.turned_points(&self.dropped);
            let shaped_from = (from, s, removed.clone(), dropped.clone());
            if self.shaped_from.as_ref() != Some(&shaped_from) {
                self.shaped = self.traced.clone().map(|o| simplified(o, &s, &removed, &dropped));
                self.shaped_from = Some(shaped_from);
            }
        }
        let mut o = self.all()?.clone();
        let removed = self.removed_turned();
        o.holes.retain(|h| !removed.iter().any(|p| outline::point_in_ring(*p, h)));
        Some(o)
    }

    /// The outline with all its holes, the ones taken out too: on the still simplified, in the
    /// preview as traced.
    fn all(&self) -> Option<&Outline> {
        match (self.step, &self.shaped) {
            (Step::Post, Some((o, _))) => Some(o),
            _ => self.traced.as_ref(),
        }
    }

    /// What simplifying made of the outline, on the still.
    fn simple(&self) -> Option<&Simple> {
        (self.step == Step::Post).then_some(self.shaped.as_ref()).flatten().map(|(_, s)| s)
    }

    /// `points` (sheet mm, the picture unturned) where they are in the turned picture.
    fn turned_points(&self, points: &[Mm]) -> Vec<Mm> {
        points.iter().map(|p| outline::turn(*p, sheet::middle(), self.turn)).collect()
    }

    /// The points of the holes taken out, where they are in the turned picture.
    fn removed_turned(&self) -> Vec<Mm> {
        self.removed.iter().map(|p| outline::turn(*p, sheet::middle(), self.turn)).collect()
    }

    /// What the buttons would do at `p` (sheet mm, in the turned picture): left, near a line of
    /// the outline (within `reach` mm) where it runs straight, set that edge level or upright;
    /// right, in a hole or near its line, take the hole out or back in. None when neither.
    fn aim_at(&self, p: Mm, reach: f64, shown: Option<&Outline>) -> Option<Aim> {
        let edge = shown.and_then(|o| {
            let near = std::iter::once(&o.outer).chain(&o.holes).map(|r| (outline::dist_to_ring(p, r), r)).filter(|(d, _)| *d <= reach).min_by(|a, b| a.0.total_cmp(&b.0));
            near.and_then(|(_, ring)| outline::edge_at(ring, p, EDGE_TOLERANCE, EDGE_LEAST))
        });
        let hole = self.all().and_then(|o| o.holes.iter().find(|h| outline::point_in_ring(p, h) || outline::dist_to_ring(p, h) <= reach)).map(|h| {
            let out = self.removed_turned().iter().any(|r| outline::point_in_ring(*r, h));
            (h.clone(), out)
        });
        let joint = self.simple().and_then(|s| s.joints.iter().copied().map(|j| (j, (j[0] - p[0]).hypot(j[1] - p[1]))).filter(|(_, d)| *d <= reach).min_by(|a, b| a.1.total_cmp(&b.1))).map(|(j, _)| j);
        (edge.is_some() || hole.is_some() || joint.is_some()).then(|| Aim { edge: edge.map(|e| (e, Aim::level(&e))), hole, joint })
    }

    /// The hole `hole` (as in [`ScanWindow::all`]) out, or back in when it was out.
    fn toggle_hole(&mut self, hole: &[Mm]) {
        let (middle, turn) = (sheet::middle(), self.turn);
        let before = self.removed.len();
        self.removed.retain(|r| !outline::point_in_ring(outline::turn(*r, middle, turn), hole));
        if self.removed.len() == before {
            // WHY a point inside it, kept unturned: a right click may be on its line, just outside;
            // and unturned, the hole stays out when the turn is changed afterwards
            if let Some(p) = inside(hole) {
                self.removed.push(outline::turn(p, middle, -turn));
            }
        }
    }

    /// The plugin's key for the name typed.
    fn key(&self) -> String {
        cnc_plugins::library::key_for(self.name.trim(), &|_| false)
    }

    /// The window's contents, as its step has it: the step's page, and below it the bar with all
    /// of its buttons.
    fn body(&mut self, ui: &mut egui::Ui, can_save_plugins: bool, has_plugin: &dyn Fn(&str) -> bool) -> Asked {
        let mut asked = Asked::Nothing;
        let outline = if self.step == Step::Intro { None } else { self.outline() };
        egui::TopBottomPanel::bottom("scan_buttons").show_separator_line(false).frame(egui::Frame::none().inner_margin(egui::Margin::symmetric(0.0, 6.0))).show_inside(ui, |ui| {
            crate::app::dialogs::dialog_buttons(ui, |ui| asked = self.buttons_ui(ui, outline.as_ref(), has_plugin));
        });
        egui::CentralPanel::default().frame(egui::Frame::none()).show_inside(ui, |ui| match self.step {
            Step::Intro => {
                if intro_ui(ui) {
                    asked = Asked::ShowSheet;
                }
            }
            Step::Preview | Step::Post => self.scan_ui(ui, outline.as_ref(), can_save_plugins, has_plugin),
        });
        asked
    }

    /// The bar at the bottom: the step's buttons, the one that leads on outermost.
    fn buttons_ui(&mut self, ui: &mut egui::Ui, outline: Option<&Outline>, has_plugin: &dyn Fn(&str) -> bool) -> Asked {
        let mut asked = Asked::Nothing;
        match self.step {
            Step::Intro => {
                if step_button(ui, true, t!("Weiter"), Way::On, true).clicked() {
                    self.start_scan(ui.ctx());
                }
            }
            Step::Preview => {
                let ready = self.flat.is_some() && self.gathering.is_none();
                let text = if self.gathering.is_some() { t!("Erfasse …") } else { t!("Weiter") };
                let tip = Tip::new(t!("Erfassen"), t!("Hält ein Standbild fest (das Mittel aus einigen Bildern, gegen das Rauschen der Kamera). Darauf lassen sich Kanten ausrichten und Löcher herausnehmen.")).when_disabled(t!("Erst das Kalibrierblatt ins Bild bringen"));
                if step_button(ui, ready, text, Way::On, true).tip(&tip).clicked() {
                    self.gathering = Some(Vec::new());
                }
                if step_button(ui, true, t!("Zurück"), Way::Back, false).clicked() {
                    self.step = Step::Intro;
                }
            }
            Step::Post => {
                let named = !self.name.trim().is_empty();
                let replaces = self.as_plugin && named && has_plugin(&self.key());
                let ready = outline.is_some() && (!self.as_plugin || named);
                let why = if outline.is_none() { t!("Kein Gegenstand erkannt") } else { t!("Erst einen Namen für das Plugin eingeben") };
                let label = if replaces { t!("Ersetzen und speichern") } else { t!("Speichern") };
                let tip = Tip::new(t!("Speichern"), t!("Legt den Umriss in Originalgröße in die Mitte der Zeichnung.")).when_disabled(why);
                if ui.add_enabled(ready, main_button(label)).tip(&tip).clicked() {
                    if let Some(o) = outline {
                        let plugin = self.as_plugin.then(|| (self.name.trim().to_string(), self.key()));
                        asked = Asked::Take(Taken { drawing: o.for_drawing(), plugin });
                    }
                }
                if step_button(ui, true, t!("Zurück"), Way::Back, false).tip(&Tip::new(t!("Zurück"), t!("Zurück zum Live-Bild, um neu zu erfassen"))).clicked() {
                    // WHY the turn too: the live picture has no slider to turn it back
                    (self.still, self.removed, self.dropped, self.turn) = (None, Vec::new(), Vec::new(), 0.0);
                    self.step = Step::Preview;
                }
            }
        }
        if ui.button(t!("Abbrechen")).clicked() {
            asked = Asked::Close;
        }
        asked
    }

    /// Step 2: the picture, and the settings beside it.
    fn scan_ui(&mut self, ui: &mut egui::Ui, outline: Option<&Outline>, can_save_plugins: bool, has_plugin: &dyn Fn(&str) -> bool) {
        let state = self.feed_state();
        ui.horizontal_top(|ui| {
            let width = (ui.available_width() - SIDE - 14.0).max(200.0);
            // WHY under the picture, in the accent: it says what a click on the picture does, so
            // it belongs where the eye is when clicking, and only on the still, where clicks work
            let footer = (self.step == Step::Post).then(|| {
                let text = t!("Linksklick auf eine gerade Kante dreht das Bild, bis sie waagerecht oder senkrecht liegt. Rechtsklick in ein Loch oder auf seinen Rand nimmt es heraus, ein zweiter holt es zurück. Rechtsklick auf einen Punkt entfernt ihn.");
                ui.painter().layout(text, egui::FontId::proportional(13.0), crate::theme::ACCENT, width - 16.0)
            });
            let below = footer.as_ref().map_or(0.0, |g| g.size().y + 12.0);
            let room = Vec2::new(width, (ui.available_height() - below).max(200.0));
            let (rect, resp) = ui.allocate_exact_size(room, Sense::click_and_drag());
            let fitted = self.fitted(rect, &state);
            if let Some(fitted) = fitted {
                self.navigate(ui, &resp, fitted);
            }
            self.picture_ui(ui, rect, &resp, &state, outline);
            if fitted.is_some() {
                self.whole_view_button(ui, rect);
                navigation_hint(ui, rect);
            }
            if let Some(galley) = footer {
                let at = Pos2::new(rect.center().x - galley.size().x / 2.0, rect.bottom() + 8.0);
                ui.painter().galley(at, galley, crate::theme::ACCENT);
            }
            ui.add_space(14.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE);
                self.settings_ui(ui, outline, can_save_plugins, has_plugin);
            });
        });
    }

    /// Where the picture lies in `room` when it is shown whole: the sheet's, or without a sheet the
    /// camera's own; `None` while there is no picture.
    fn fitted(&self, room: Rect, state: &FeedState) -> Option<Rect> {
        let size = if self.picture().is_some() {
            let (lo, hi) = sheet::page();
            [(hi[0] - lo[0]) as f32, (hi[1] - lo[1]) as f32]
        } else if let FeedState::Live { picture, .. } = state {
            [picture.size[0] as f32, picture.size[1] as f32]
        } else {
            return None;
        };
        Some(preview::fit(room, size).0)
    }

    /// Zoom and move the picture: any scroll, a pinch or ⌘ + scroll zoom toward the pointer, a
    /// drag with any button moves it. A click stays a click (it turns the picture or takes a hole
    /// out).
    fn navigate(&mut self, ui: &egui::Ui, resp: &egui::Response, fitted: Rect) {
        // WHY every frame: the room changes with the window, and the picture with the step (the
        // camera's own, then the sheet); the view stays where the picture still fills its room
        self.view = self.view.moved(Vec2::ZERO, fitted);
        if resp.hovered() {
            let (scroll, zoom, at) = ui.input(|i| (i.smooth_scroll_delta, i.zoom_delta(), i.pointer.hover_pos()));
            // WHY every scroll zooms here, unlike in the drawing (#79): a mouse that scrolls
            // smoothly can not be told from a trackpad, so its scroll would only move the picture,
            // and the picture is mostly seen whole, where there is nothing to move. ⌘ is no help
            // either: macOS tells only the window in front which keys are held, and that is
            // mostly the drawing.
            let moved = crate::app::navigation::scroll_move(scroll, true);
            self.view = self.view.moved(moved.pan, fitted);
            if let (Some(at), true) = (at, zoom * moved.zoom != 1.0) {
                self.view = self.view.zoomed(zoom * moved.zoom, at, fitted);
            }
        }
        if resp.dragged() {
            self.view = self.view.moved(resp.drag_delta(), fitted);
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        }
    }

    /// The button at the picture's top right that shows it whole again, as "Ganze Ansicht" does
    /// in the drawing.
    fn whole_view_button(&mut self, ui: &mut egui::Ui, picture: Rect) {
        let at = Rect::from_min_size(picture.right_top() + Vec2::new(-36.0, 8.0), Vec2::splat(28.0));
        let whole = self.view.whole();
        let tip = Tip::new(t!("Ganze Ansicht"), t!("Zeigt das ganze Bild wieder. Im Bild zoomt Scrollen zum Mauszeiger hin, Ziehen verschiebt es.")).when_disabled(t!("Das ganze Bild ist schon zu sehen. Zum Hineinzoomen über dem Bild scrollen."));
        let clicked = ui.allocate_new_ui(egui::UiBuilder::new().max_rect(at), |ui| {
            ui.add_enabled_ui(!whole, |ui| crate::app::icons::icon_button_tip(ui, crate::app::Icon::ZoomFit, false, tip).clicked()).inner
        });
        if clicked.inner {
            self.view = preview::View::default();
        }
    }

    /// The picture: the sheet drawn straight with the outline (a click there takes a hole out on
    /// the still), or, without a sheet, the camera's own, so the person sees what it sees.
    fn picture_ui(&mut self, ui: &egui::Ui, rect: Rect, resp: &egui::Response, state: &FeedState, outline: Option<&Outline>) {
        let ctx = ui.ctx().clone();
        ui.painter().rect_filled(rect, 4.0, crate::theme::field_bg());
        // zoomed in, the picture is larger than its room: nothing is drawn outside it
        let painter = ui.painter().with_clip_rect(rect);
        let whole = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        if let Some(picture) = self.picture().cloned() {
            let tex = preview::texture(&ctx, &mut self.texture, "scan_sheet", picture.number, || egui::ColorImage::from_gray([picture.gray.width, picture.gray.height], &picture.gray.pixels));
            let (lo, hi) = sheet::page();
            let (fitted, k) = preview::fit(rect, [(hi[0] - lo[0]) as f32, (hi[1] - lo[1]) as f32]);
            let (shown, k) = self.view.apply(fitted, k);
            preview::paint_turned(&painter, tex, shown, k, sheet::middle(), lo, self.turn);
            let to_screen = |p: Mm| Pos2::new(shown.left() + (p[0] - lo[0]) as f32 * k, shown.top() + (p[1] - lo[1]) as f32 * k);
            if let Some(o) = outline {
                preview::paint_outline(&painter, o, &to_screen, self.all().map(|t| (t, self.removed_turned())));
                if let Some(simple) = self.simple() {
                    preview::paint_joints(&painter, &simple.joints, &to_screen);
                }
            }
            if self.still.is_some() {
                let to_sheet = |at: Pos2| [lo[0] + ((at.x - shown.left()) / k) as f64, lo[1] + ((at.y - shown.top()) / k) as f64];
                let hover = resp.hover_pos();
                let aim = hover.and_then(|at| self.aim_at(to_sheet(at), (EDGE_REACH / k) as f64, outline));
                if let (Some(aim), Some(at)) = (&aim, hover) {
                    preview::paint_aim(&painter, aim, &to_screen, at);
                    ctx.set_cursor_icon(aim.cursor());
                }
                if let Some(aim) = aim {
                    if let (true, Some((edge, _))) = (resp.clicked(), &aim.edge) {
                        self.turn = wrapped(self.turn + Aim::correction(edge));
                    }
                    if resp.secondary_clicked() {
                        // WHY the point first: it is the smaller, more exact aim of the two
                        match (aim.joint, &aim.hole) {
                            (Some(j), _) => self.dropped.push(outline::turn(j, sheet::middle(), -self.turn)),
                            (None, Some((ring, _))) => self.toggle_hole(ring),
                            _ => {}
                        }
                    }
                }
            }
        } else {
            match state {
                FeedState::Live { picture, number } => {
                    let tex = preview::texture(&ctx, &mut self.camera_texture, "scan_camera", *number, || picture.as_ref().clone());
                    let (fitted, k) = preview::fit(rect, [picture.size[0] as f32, picture.size[1] as f32]);
                    let (shown, _) = self.view.apply(fitted, k);
                    painter.image(tex, shown, whole, Color32::WHITE);
                }
                FeedState::Starting => drop(ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, t!("Kamera startet …"), egui::FontId::proportional(15.0), muted())),
                FeedState::Failed(trouble) => drop(ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, &trouble.why, egui::FontId::proportional(15.0), ink())),
            }
        }
    }

    /// The column beside the picture, as the step has it: in the preview what the camera sees,
    /// the camera and the threshold; on the still the sliders that make the shape, and the plugin.
    fn settings_ui(&mut self, ui: &mut egui::Ui, outline: Option<&Outline>, can_save_plugins: bool, has_plugin: &dyn Fn(&str) -> bool) {
        let full = ui.available_width();
        let slider = |ui: &mut egui::Ui, label: String, help: String, add: egui::Slider| {
            crate::props::label(ui, &label).tip(&Tip::new(label.clone(), help.clone()));
            // WHY 90: the value box beside the slider, with a unit, takes about that
            ui.spacing_mut().slider_width = full - 90.0;
            ui.add(add).tip(&Tip::new(label, help));
        };
        if self.step == Step::Post {
            self.post_settings_ui(ui, outline, can_save_plugins, has_plugin, &slider);
        } else {
            self.preview_settings_ui(ui, outline, &slider);
        }
        // the set-up in the room left below: how the camera is to stand over the sheet
        ui.add_space(12.0);
        let (room, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ui.available_height().max(0.0)), Sense::hover());
        if room.height() > 80.0 {
            illustration::paint(ui.painter(), room, egui::Align::Max);
        }
    }

    /// Step 2's column: the sheet found, the camera, the threshold, what is found.
    fn preview_settings_ui(&mut self, ui: &mut egui::Ui, outline: Option<&Outline>, slider: &dyn Fn(&mut egui::Ui, String, String, egui::Slider)) {
        if let Some((_, tags, mm)) = &self.flat {
            ui.label(egui::RichText::new(t!("Blatt erkannt: %{n} von %{all} Markern, ≈ %{len} pro Pixel", n = tags, all = sheet::tags().len(), len = shape_edit::units::len(*mm))).small().color(muted()));
        }
        if self.cameras.len() > 1 {
            crate::props::label(ui, &t!("Kamera"));
            let mut chosen = self.camera;
            egui::ComboBox::from_id_salt("scan_camera").width(ui.available_width()).selected_text(self.cameras.get(chosen as usize).cloned().unwrap_or_default()).show_ui(ui, |ui| {
                for (i, name) in self.cameras.iter().enumerate() {
                    ui.selectable_value(&mut chosen, i as u32, name);
                }
            });
            if chosen != self.camera {
                self.camera = chosen;
                self.choices.remember(&self.cameras, chosen as usize);
                self.feed = Some(CameraFeed::start(ui.ctx().clone(), chosen, Purpose::Scan));
                (self.flat, self.still, self.gathering, self.sent) = (None, None, None, 0);
            }
        }
        slider(ui, t!("Schwelle"), t!("Dunkler als dieser Wert ist Gegenstand, heller ist Papier. Höher nehmen, wenn helle Stellen des Gegenstands fehlen; niedriger, wenn Schatten mitgenommen werden."), egui::Slider::new(&mut self.settings.threshold, 0..=255));
        self.nothing_found_ui(ui, outline);
    }

    /// A word when the sheet is seen but no object on it. // WHY no more than that: its size is
    /// on the picture already, beside the outline.
    fn nothing_found_ui(&self, ui: &mut egui::Ui, outline: Option<&Outline>) {
        if outline.is_none() && self.picture().is_some() {
            ui.add_space(6.0);
            ui.label(egui::RichText::new(t!("Kein Gegenstand erkannt")).color(muted()));
        }
    }

    /// Step 3's column: the sliders that make the shape on the still, what it is, the plugin.
    fn post_settings_ui(&mut self, ui: &mut egui::Ui, outline: Option<&Outline>, can_save_plugins: bool, has_plugin: &dyn Fn(&str) -> bool, slider: &dyn Fn(&mut egui::Ui, String, String, egui::Slider)) {
        slider(ui, t!("Minimale Fläche"), t!("Flächen und Löcher, die kleiner sind, werden übergangen: Krümel, Staub, Reste eines Schattens."), crate::widgets::unit_field::length_slider(&mut self.settings.min_area, 0.0..=500.0, 0, true).logarithmic(true));
        slider(ui, t!("Glättung"), t!("Wie stark der Rand geglättet wird: Zacken, die kürzer sind, verschwinden. Mehr Glättung, weniger Knoten."), crate::widgets::unit_field::length_slider(&mut self.settings.smoothing, 0.0..=5.0, 1, false));
        slider(ui, t!("Drehung"), t!("Dreht das Bild, falls der Gegenstand nicht ganz gerade lag. Der Umriss wird aus dem gedrehten Bild genommen."), egui::Slider::new(&mut self.turn, -180.0..=180.0).suffix(" °").max_decimals(1));
        slider(ui, t!("Vereinfachen"), t!("Macht den Umriss aus geraden Linien und Kreisbögen: Was fast gerade ist, wird gerade, was fast rund ist, ein Bogen. Der Wert ist, wie weit sie höchstens vom gescannten Umriss abweichen dürfen: größer, weniger und gröbere Stücke; kleiner, mehr Stücke, näher am Scan. Die Punkte zeigen, wo die Stücke aneinanderstoßen."), crate::widgets::unit_field::length_slider(&mut self.simplify.tolerance, 0.05..=2.0, 2, false).logarithmic(true));
        self.nothing_found_ui(ui, outline);
        ui.add_space(8.0);
        let tip = Tip::new(t!("Als Plugin speichern"), t!("Der Umriss wird ein Plugin: Es steht danach in der Plugin-Liste für jede Zeichnung bereit und hat immer die Größe des Gegenstands."));
        let tip = if can_save_plugins { tip } else { tip.when_disabled(t!("Kein Plugin-Ordner")) };
        let switched_on = ui.add_enabled(can_save_plugins, egui::Checkbox::new(&mut self.as_plugin, t!("Als Plugin speichern"))).tip(&tip).changed() && self.as_plugin;
        let named = !self.name.trim().is_empty();
        let replaces = self.as_plugin && named && has_plugin(&self.key());
        if self.as_plugin {
            crate::props::label(ui, &t!("Name"));
            let field = ui.add(egui::TextEdit::singleline(&mut self.name).desired_width(f32::INFINITY).hint_text(t!("z. B. Maulschlüssel 13")));
            // WHY: switched on, the name is what is wanted next
            if switched_on {
                field.request_focus();
                self.name_missed = false;
            }
            // WHY only once left: while it is first being typed into, "required" would only nag
            // as it is now, typed into this frame or not
            let empty = self.name.trim().is_empty();
            if field.lost_focus() && empty {
                self.name_missed = true;
            }
            if !empty {
                self.name_missed = false;
            }
            if self.name_missed {
                ui.painter().rect_stroke(field.rect, 3.0, Stroke::new(1.5_f32, crate::theme::error()));
                ui.label(egui::RichText::new(t!("Pflichtfeld")).small().color(crate::theme::error()));
            }
            if replaces {
                ui.label(egui::RichText::new(t!("Ein Plugin dieses Namens gibt es schon – es wird ersetzt.")).small().color(crate::theme::error()));
            }
        }
    }
}

/// Step 1: what it is for, the sheet to print, how it goes, and the picture of it. Returns
/// whether the calibration sheet was asked for (its link in the text).
fn intro_ui(ui: &mut egui::Ui) -> bool {
    ui.add_space(6.0);
    ui.label(egui::RichText::new(t!("Kontur eines Gegenstands importieren")).size(26.0).strong().color(ink()));
    ui.add_space(6.0);
    let tip = Tip::new(t!("Kalibrierblatt"), t!("Öffnet das Blatt als PDF. In Originalgröße (100 %) drucken, nicht „An Seite anpassen“. Seine Marker sagen der Kamera, wo das Blatt liegt und wie groß ein Millimeter ist."));
    let sheet = rich(ui, &t!("Für ein **Shadowboard** oder einen **Werkzeughalter**, für eine Schablone oder ein Ersatzteil: Den Gegenstand auf das [[Kalibrierblatt]] legen, die Kamera positionieren, den Umriss scannen – in Originalgröße, bereit zum Fräsen."), 15.0, &tip);
    ui.add_space(8.0);
    rich(ui, &t!("Das Schöne daran: Als **Plugin** abgelegt, wird jede Kontur Teil einer eigenen **Bibliothek** – jederzeit wieder verwendbar, in jeder Zeichnung."), 15.0, &tip);
    ui.add_space(40.0);
    flow(ui, &[t!("Scannen"), t!("Kontur"), t!("Fräsen")]);
    ui.add_space(8.0);
    let (rect, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
    illustration::paint(ui.painter(), rect, egui::Align::Center);
    sheet
}

/// A text, wrapped to the width there is, with the words between `**` in the accent and the one
/// between `[[` and `]]` a link with a download mark (the translation marks its own words).
/// Returns whether the link was clicked.
fn rich(ui: &mut egui::Ui, text: &str, size: f32, link_tip: &Tip) -> bool {
    let mut clicked = false;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for (i, piece) in text.split("[[").enumerate() {
            let (link, rest) = match piece.split_once("]]") {
                Some((link, rest)) if i > 0 => (Some(link), rest),
                _ => (None, piece),
            };
            if let Some(link) = link {
                let word = ui.add(egui::Link::new(egui::RichText::new(link).size(size).color(crate::theme::ACCENT).underline())).tip(link_tip);
                ui.add_space(3.0);
                let mark = download_mark(ui, size).tip(link_tip);
                clicked |= word.clicked() || mark.clicked();
            }
            for (k, part) in rest.split("**").enumerate() {
                let colour = if k % 2 == 1 { crate::theme::ACCENT } else { muted() };
                ui.label(egui::RichText::new(part).size(size).color(colour));
            }
        }
    });
    clicked
}

/// A small download mark the height of the text: an arrow down into a tray, clickable.
fn download_mark(ui: &mut egui::Ui, size: f32) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let stroke = egui::Stroke::new(1.6_f32, crate::theme::ACCENT);
    let (c, w, h) = (r.center(), r.width(), r.height());
    let p = ui.painter();
    let tip = Pos2::new(c.x, c.y + h * 0.15);
    p.line_segment([Pos2::new(c.x, r.top() + h * 0.08), tip], stroke);
    p.line_segment([tip, tip + Vec2::new(-w * 0.22, -h * 0.22)], stroke);
    p.line_segment([tip, tip + Vec2::new(w * 0.22, -h * 0.22)], stroke);
    let (l, rr, b) = (r.left() + w * 0.12, r.right() - w * 0.12, r.bottom() - h * 0.1);
    p.line_segment([Pos2::new(l, b - h * 0.2), Pos2::new(l, b)], stroke);
    p.line_segment([Pos2::new(l, b), Pos2::new(rr, b)], stroke);
    p.line_segment([Pos2::new(rr, b), Pos2::new(rr, b - h * 0.2)], stroke);
    resp
}

/// The way it goes, as words with arrows between them, in the middle of the row. WHY the arrows
/// are drawn: the program's font has no "→".
fn flow(ui: &mut egui::Ui, words: &[String]) {
    let font = egui::FontId::proportional(17.0);
    let galleys: Vec<_> = words.iter().map(|w| ui.painter().layout_no_wrap(w.clone(), font.clone(), crate::theme::ACCENT)).collect();
    let (gap, arrow) = (14.0, 22.0);
    let height = galleys.iter().map(|g| g.size().y).fold(0.0, f32::max);
    let width = galleys.iter().map(|g| g.size().x).sum::<f32>() + (galleys.len().saturating_sub(1)) as f32 * (arrow + 2.0 * gap);
    let (row, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
    let mut x = row.center().x - width / 2.0;
    let stroke = egui::Stroke::new(2.0_f32, muted());
    for (i, g) in galleys.into_iter().enumerate() {
        if i > 0 {
            let y = row.center().y;
            let (from, to) = (Pos2::new(x + gap, y), Pos2::new(x + gap + arrow, y));
            ui.painter().line_segment([from, to], stroke);
            ui.painter().line_segment([to, to + Vec2::new(-6.0, -5.0)], stroke);
            ui.painter().line_segment([to, to + Vec2::new(-6.0, 5.0)], stroke);
            x += arrow + 2.0 * gap;
        }
        let w = g.size().x;
        ui.painter().galley(Pos2::new(x, row.center().y - g.size().y / 2.0), g, crate::theme::ACCENT);
        x += w;
    }
}

/// The button that leads on, as in every dialog: the accent, outermost in the bar.
fn main_button(text: String) -> egui::Button<'static> {
    egui::Button::new(egui::RichText::new(text).strong().color(crate::theme::INK)).fill(crate::theme::ACCENT).min_size(Vec2::new(80.0, 30.0)).rounding(4.0)
}

/// Which way a button leads: on to the next step, or back to the one before.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Way {
    On,
    Back,
}

/// A button to the next step (a double chevron after `text`) or the one before (before it); the
/// yellow main button when `main`.
// WHY drawn, not « »: in the UI's font those are thin and small beside the words; drawn, they
// are as crisp as the icons and take the text's colour
fn step_button(ui: &mut egui::Ui, enabled: bool, text: String, way: Way, main: bool) -> egui::Response {
    // room for the chevrons, made of spaces in the label so the button grows by it
    let label = match way {
        Way::On => format!("{text}      "),
        Way::Back => format!("      {text}"),
    };
    let button = if main { main_button(label) } else { egui::Button::new(label).min_size(Vec2::new(80.0, 30.0)).rounding(4.0) };
    let resp = ui.add_enabled(enabled, button);
    let colour = if main { crate::theme::INK } else { ui.style().interact(&resp).fg_stroke.color };
    let colour = if enabled { colour } else { colour.gamma_multiply(0.4) };
    let (r, cy) = (resp.rect, resp.rect.center().y);
    let stroke = Stroke::new(1.8_f32, colour);
    // two chevrons 5 apart, each 4 wide and 8 high, 11 in from the edge
    let (first, dir) = match way {
        Way::On => (r.right() - 11.0 - 9.0, 1.0),
        Way::Back => (r.left() + 11.0 + 9.0, -1.0),
    };
    for k in 0..2 {
        let tip_x = first + dir * (k as f32 * 5.0);
        let back_x = tip_x - dir * 4.0;
        ui.painter().add(egui::Shape::line(vec![Pos2::new(back_x, cy - 4.0), Pos2::new(tip_x, cy), Pos2::new(back_x, cy + 4.0)], stroke));
    }
    resp
}

/// Where the window opens and how large: as the main window less [`SMALLER`] all round, in its
/// middle, but never smaller than [`LEAST`]. Taken once, when it opens: the main window resized
/// later does not resize this one.
fn placement(ctx: &egui::Context) -> (Option<Pos2>, Vec2) {
    let (inner, outer) = ctx.input(|i| (i.viewport().inner_rect, i.viewport().outer_rect));
    let size = inner.map_or(LEAST, |r| (r.size() - Vec2::splat(SMALLER)).max(LEAST));
    // WHY not left of or above the main window: larger than it (the least size), it would start off the screen
    let at = outer.or(inner).map(|r| (r.center() - size / 2.0).max(r.min));
    (at, size)
}

/// The pixel-by-pixel mean of pictures of one size.
/// What simplifying made of an outline, beside the outline: where its pieces meet (sheet mm).
struct Simple {
    joints: Vec<Mm>,
}

/// How finely the arcs are given as points again (mm a chord may be off its arc): far below what
/// a cutter makes of it.
const ARC_CHORD_ERROR: f64 = 0.01;

/// `o` with each ring made of lines and arcs ([`cnc_tracecraft::simplify`]), as points again; a
/// ring too small for it stays as it was, and so does a hole taken out (one with a point of
/// `removed` in it).
// WHY a hole taken out is left as traced: it is no part of the shape, so its pieces would only
// count where they don't belong (the numbers, the deviation, the dots); it is still drawn, grey,
// to be clicked back in
fn simplified(o: Outline, settings: &cnc_tracecraft::Settings, removed: &[Mm], dropped: &[Mm]) -> (Outline, Simple) {
    let mut simple = Simple { joints: Vec::new() };
    let mut ring = |r: Vec<Mm>| match cnc_tracecraft::simplify_dropping(&r, settings, dropped, DROP_REACH) {
        Some(c) => {
            simple.joints.extend(c.vertices.iter().map(|v| v.p));
            c.points(ARC_CHORD_ERROR)
        }
        None => r,
    };
    let outer = ring(o.outer);
    let holes = o.holes.into_iter().map(|h| if removed.iter().any(|p| outline::point_in_ring(*p, &h)) { h } else { ring(h) }).collect();
    (Outline { outer, holes }, simple)
}

/// How near a joint taken out its point must still be to take it out again after the outline is
/// simplified anew (mm): joints move a little when the picture or a slider changes.
const DROP_REACH: f64 = 1.5;

/// How near the outline the pointer is to take its edge (screen points).
const EDGE_REACH: f32 = 8.0;
/// How far an edge's points may be off its straight line (mm): above the outline's own wobble
/// (a quarter mm to a pixel, smoothed), below a corner's rounding.
const EDGE_TOLERANCE: f64 = 0.4;
/// The shortest edge (mm): shorter, the line through it says too little of how the object lies.
const EDGE_LEAST: f64 = 5.0;

/// A point surely inside `ring`: its middle when that is in it, else the middle between one of
/// its points and the one across (a ring bent round its middle, like a C, has that outside).
fn inside(ring: &[Mm]) -> Option<Mm> {
    let n = ring.len();
    let m = [ring.iter().map(|p| p[0]).sum::<f64>() / n as f64, ring.iter().map(|p| p[1]).sum::<f64>() / n as f64];
    std::iter::once(m)
        .chain((0..n).map(|i| {
            let (a, b) = (ring[i], ring[(i + n / 2) % n]);
            [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
        }))
        .find(|p| outline::point_in_ring(*p, ring))
}

/// `degrees` as the turn slider has it, -180 to 180.
fn wrapped(degrees: f64) -> f64 {
    (degrees + 180.0).rem_euclid(360.0) - 180.0
}

fn mean(pictures: &[Arc<Gray>]) -> Gray {
    let first = &pictures[0];
    let pixels = (0..first.pixels.len()).map(|i| (pictures.iter().map(|g| g.pixels.get(i).copied().unwrap_or(255) as u32).sum::<u32>() / pictures.len() as u32) as u8).collect();
    Gray { width: first.width, height: first.height, pixels }
}

/// How the picture is zoomed and moved, at its bottom right: that a scroll zooms here, and not
/// moves as in the drawing, is not to be guessed.
fn navigation_hint(ui: &egui::Ui, picture: Rect) {
    let painter = ui.painter().with_clip_rect(picture);
    let galley = painter.layout_no_wrap(t!("Scrollen: zoomen · Ziehen: verschieben"), egui::FontId::proportional(12.0), Color32::WHITE);
    let at = egui::Align2::RIGHT_BOTTOM.anchor_size(picture.right_bottom() - Vec2::splat(10.0), galley.size());
    painter.rect_filled(at.expand(4.0), 3.0, Color32::from_black_alpha(170));
    painter.galley(at.min, galley, Color32::WHITE);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hole_toggled_from_its_edge_is_marked_inside_even_when_its_middle_is_not() {
        // a C: a 30 mm square less its middle and right part, the middle of it outside
        let c: Vec<Mm> = vec![[0.0, 0.0], [30.0, 0.0], [30.0, 10.0], [10.0, 10.0], [10.0, 20.0], [30.0, 20.0], [30.0, 30.0], [0.0, 30.0]];
        let p = inside(&c).expect("a point inside");
        assert!(outline::point_in_ring(p, &c), "{p:?}");
        let mut window = ScanWindow::new(&egui::Context::default(), Default::default());
        window.toggle_hole(&c);
        assert_eq!(window.removed.len(), 1);
        assert!(outline::point_in_ring(window.removed[0], &c));
        window.toggle_hole(&c);
        assert!(window.removed.is_empty(), "a second time, back in");
    }

    #[test]
    fn the_outline_is_found_live_and_simplified_on_the_still() {
        // the whole page drawn straight, white, with a dark 60 × 120 mm block in the middle
        let (w, h) = ((sheet::WIDTH * PER_MM).round() as usize, (sheet::HEIGHT * PER_MM).round() as usize);
        let mut page = Gray { width: w, height: h, pixels: vec![240; w * h] };
        for y in (88.5 * PER_MM) as usize..(208.5 * PER_MM) as usize {
            for x in (75.0 * PER_MM) as usize..(135.0 * PER_MM) as usize {
                page.pixels[y * w + x] = 40;
            }
        }
        // and a square hole of 20 mm in it
        for y in (130.0 * PER_MM) as usize..(150.0 * PER_MM) as usize {
            for x in (95.0 * PER_MM) as usize..(115.0 * PER_MM) as usize {
                page.pixels[y * w + x] = 240;
            }
        }
        let mut window = ScanWindow::new(&egui::Context::default(), Default::default());
        window.flat = Some((Shot { number: 1, gray: Arc::new(page) }, 20, 0.3));
        window.step = Step::Preview;
        let [ow, oh] = window.outline().expect("found live").size();
        assert!((ow - 60.0).abs() < 1.0 && (oh - 120.0).abs() < 1.0, "{ow} × {oh}");
        assert!(window.simple().is_none(), "live, the outline as traced");
        window.step = Step::Post;
        assert_eq!(window.outline().expect("found, simplified").holes.len(), 1);
        assert_eq!(window.simple().map(|s| s.joints.len()), Some(8), "the block's corners and its hole's");
        // the hole taken out: left as traced, no corners of it
        window.removed.push([105.0, 140.0]);
        assert_eq!(window.outline().expect("found").holes.len(), 0);
        assert_eq!(window.simple().map(|s| s.joints.len()), Some(4));
        assert_eq!(window.all().map(|o| o.holes[0].clone()), window.traced.as_ref().map(|o| o.holes[0].clone()));
        // a corner of the block taken out with a right click: three left, kept on a slider's change
        let corner = window.simple().unwrap().joints.iter().copied().min_by(|a, b| (a[0] + a[1]).total_cmp(&(b[0] + b[1]))).unwrap();
        window.dropped.push(corner);
        window.outline();
        assert_eq!(window.simple().map(|s| s.joints.len()), Some(3));
        window.simplify.tolerance = 0.4;
        window.outline();
        assert_eq!(window.simple().map(|s| s.joints.len()), Some(3));
    }

    #[test]
    fn the_picture_zooms_with_any_scroll_and_a_pinch() {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx, false);
        let mut window = ScanWindow::new(&ctx, Default::default());
        let page = Gray { width: 20, height: 30, pixels: vec![240; 600] };
        window.flat = Some((Shot { number: 1, gray: Arc::new(page) }, 20, 0.3));
        window.step = Step::Preview;
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1200.0, 800.0));
        let frame = |window: &mut ScanWindow, events: Vec<egui::Event>| {
            let input = egui::RawInput { screen_rect: Some(screen), events, ..Default::default() };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| window.scan_ui(ui, None, false, &|_| false));
            });
        };
        let at = Pos2::new(300.0, 300.0);
        frame(&mut window, vec![egui::Event::PointerMoved(at)]);
        frame(&mut window, vec![egui::Event::PointerMoved(at)]);
        frame(&mut window, vec![egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Line, delta: Vec2::new(0.0, 3.0), modifiers: Default::default() }]);
        for _ in 0..30 {
            frame(&mut window, vec![]);
        }
        assert!(window.view.zoom > 1.2, "the wheel zooms: {:?}", window.view);
        // a mouse that scrolls smoothly, as a trackpad does, zooms too, without ⌘: macOS tells
        // this window of no key held while the drawing is in front
        window.view = Default::default();
        for _ in 0..20 {
            frame(&mut window, vec![egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: Vec2::new(1.0, 2.0), modifiers: Default::default() }]);
        }
        for _ in 0..30 {
            frame(&mut window, vec![]);
        }
        assert!(window.view.zoom > 1.05, "a smooth scroll zooms: {:?}", window.view);
        // the same through the whole window, on the still, with a pinch
        window.view = Default::default();
        window.still = window.flat.as_ref().map(|f| f.0.clone());
        window.step = Step::Post;
        let mut asked = |events: Vec<egui::Event>| {
            let input = egui::RawInput { screen_rect: Some(screen), events, ..Default::default() };
            let _ = ctx.run(input, |ctx| drop(window.show(ctx, false, &|_| false)));
        };
        asked(vec![egui::Event::PointerMoved(at)]);
        asked(vec![egui::Event::PointerMoved(at)]);
        asked(vec![egui::Event::Zoom(1.5)]);
        asked(vec![]);
        drop(asked);
        assert!(window.view.zoom > 1.4, "a pinch zooms: {:?}", window.view);
    }

    #[test]
    fn the_still_is_the_mean_of_the_pictures_against_the_cameras_noise() {
        let g = |v: u8| Arc::new(Gray { width: 2, height: 1, pixels: vec![v, 255 - v] });
        let m = mean(&[g(10), g(20), g(30)]);
        assert_eq!(m.pixels, vec![20, 235]);
    }
}
