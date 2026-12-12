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
use super::shape::{is_corner, At, Handle, Ring, Shape, CHORD_ERROR};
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
    /// As it is to be in the drawing, each edge a path or a circle of its own, as shown: turned,
    /// the middle of its box at 0, y up (the sheet's runs down); the outer edge first, then the
    /// holes not taken out.
    pub rings: Vec<Ring>,
    /// Its width and height (mm).
    pub size: [f64; 2],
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
    /// How far the picture is turned, and the outline with it (degrees, clockwise as the sheet is
    /// seen, about the sheet's middle). Turning only turns: the outline is made on the picture as
    /// it was taken, and turned as a whole.
    turn: f64,
    /// The outline traced on the picture as it was taken, and what it was traced from (the
    /// picture's number, the settings): in the preview, and to begin the outline on the still with.
    traced: Option<Outline>,
    traced_from: Option<(u64, Settings)>,
    /// How the outline is made of straight lines and arcs on the still ([`cnc_tracecraft`]).
    simplify: cnc_tracecraft::Settings,
    /// The outline on the still: the one the person makes, and every change works on.
    shape: Option<Shape>,
    /// What a slider held makes of `shape`: shown until it is let go, then it is `shape`.
    trying: Option<Shape>,
    /// The point chosen: its handles are shown, to be dragged.
    selected: Option<At>,
    /// The point or the handle being dragged.
    dragging: Option<Dragging>,
    /// The outline and the turn as they were when a point or a slider was taken: kept to be
    /// undone once it is let go.
    gesture: Option<(Shape, f64)>,
    /// The outlines and turns before each change, the last on top: the window's own undo.
    history: Vec<(Shape, f64)>,
    /// What is shown: the outline, turned with the picture. As [`ScanWindow::outline`] made it last.
    shown: Option<Shown>,
    as_plugin: bool,
    name: String,
    /// The plugin's name field was left empty: it says it is needed until something is typed.
    name_missed: bool,
    texture: Option<(egui::TextureHandle, u64)>,
    camera_texture: Option<(egui::TextureHandle, u64)>,
    /// How far the picture is zoomed in and moved.
    view: preview::View,
    /// Shown inside the main window, as a window of it: there it gets the drawing's keys.
    embedded: bool,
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
            traced: None,
            traced_from: None,
            simplify: cnc_tracecraft::Settings::default(),
            shape: None,
            trying: None,
            selected: None,
            dragging: None,
            gesture: None,
            history: Vec::new(),
            shown: None,
            as_plugin: false,
            name: String::new(),
            name_missed: false,
            texture: None,
            camera_texture: None,
            view: preview::View::default(),
            embedded: false,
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
            self.embedded = class == egui::ViewportClass::Embedded;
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

    /// Whether it is shown inside the main window, so that the keys pressed in it are the
    /// drawing's too.
    pub fn embedded(&self) -> bool {
        self.embedded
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
                            // a new still, a new outline
                            (self.shape, self.trying, self.gesture, self.dragging, self.selected) = (None, None, None, None, None);
                            self.history.clear();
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

    /// The outline as it is taken, turned with the picture, without the holes taken out: on the
    /// still the one the person makes ([`Shape`]), in the preview as traced. What is shown
    /// ([`Shown`]) is set with it.
    // WHY made on the picture as taken, and only the result turned: turning is turning, no
    // filter. Traced anew on the turned picture, the outline came out with its points elsewhere
    // and some of them gone; turned as a whole, every point keeps its place on the object.
    fn outline(&mut self) -> Option<Outline> {
        let picture = self.picture()?.clone();
        let post = self.step == Step::Post;
        // WHY traced on the still only until there is an outline: from then on that is the one
        // truth, and the sliders work on it as it is, never on the picture again
        if !post || self.shape.is_none() {
            let from = (picture.number, self.settings);
            if self.traced_from != Some(from) {
                self.traced = outline::trace(&inner_of(&picture.gray), sheet::inner().0, PER_MM, &self.settings);
                self.traced_from = Some(from);
            }
            if post {
                self.shape = self.traced.as_ref().map(|o| Shape::of(o, &self.simplify));
            }
        }
        self.shown = match (post, self.trying.as_ref().or(self.shape.as_ref())) {
            (true, Some(s)) => Some(self.shown_of(s)),
            _ => self.traced.as_ref().map(|o| Shown { all: self.turned_outline(o), out: vec![false; o.holes.len()], joints: Vec::new(), circles: Vec::new(), chosen: None }),
        };
        let shown = self.shown.as_ref()?;
        let holes = shown.all.holes.iter().zip(&shown.out).filter(|(_, out)| !**out).map(|(h, _)| h.clone()).collect();
        Some(Outline { outer: shown.all.outer.clone(), holes })
    }

    /// `s` as it is shown: as points, turned with the picture.
    fn shown_of(&self, s: &Shape) -> Shown {
        let ring = |r: &Ring| self.turned_points(&r.points(CHORD_ERROR));
        let all = Outline { outer: ring(&s.outer), holes: s.holes.iter().map(|h| ring(&h.ring)).collect() };
        let joints = s.kept().flat_map(|(_, r)| r.nodes().iter().map(|n| self.turned(n.pos))).collect();
        let circles = s.kept().filter_map(|(_, r)| if let Ring::Circle { centre, radius } = r { Some((self.turned(*centre), *radius)) } else { None }).collect();
        let chosen = self.selected.and_then(|at| s.node(at)).map(|n| {
            let handles = [(Handle::In, n.cp_in), (Handle::Out, n.cp_out)].into_iter().filter(|(_, h)| (h[0] - n.pos[0]).hypot(h[1] - n.pos[1]) > 1e-6);
            (self.turned(n.pos), handles.map(|(which, h)| (which, self.turned(h))).collect())
        });
        Shown { all, out: s.holes.iter().map(|h| h.out).collect(), joints, circles, chosen }
    }

    /// `o` (sheet mm, the picture unturned) where it is in the turned picture.
    fn turned_outline(&self, o: &Outline) -> Outline {
        let ring = |r: &Vec<Mm>| self.turned_points(r);
        Outline { outer: ring(&o.outer), holes: o.holes.iter().map(ring).collect() }
    }

    /// `points` (sheet mm, the picture unturned) where they are in the turned picture.
    fn turned_points(&self, points: &[Mm]) -> Vec<Mm> {
        points.iter().map(|p| self.turned(*p)).collect()
    }

    /// `p` (sheet mm, the picture unturned) where it is in the turned picture.
    fn turned(&self, p: Mm) -> Mm {
        // WHY not turned by 0: the points stay exactly as they are
        if self.turn == 0.0 {
            p
        } else {
            outline::turn(p, sheet::middle(), self.turn)
        }
    }

    /// `p` (sheet mm, in the turned picture) where it is in the picture unturned.
    fn unturned(&self, p: Mm) -> Mm {
        if self.turn == 0.0 {
            p
        } else {
            outline::turn(p, sheet::middle(), -self.turn)
        }
    }

    /// The outline on the still and the turn, as undoing brings them back.
    fn state(&self) -> Option<(Shape, f64)> {
        self.shape.clone().map(|s| (s, self.turn))
    }

    /// `before` kept to be undone, unless nothing changed since.
    fn remember(&mut self, before: (Shape, f64)) {
        if self.state().as_ref() != Some(&before) {
            self.history.push(before);
        }
    }

    /// `change` done, to be undone.
    fn change(&mut self, change: impl FnOnce(&mut ScanWindow)) {
        let before = self.state();
        change(self);
        if let Some(before) = before {
            self.remember(before);
        }
    }

    /// A point or a slider taken, `before` as it was then: kept until it is let go.
    fn begin(&mut self, before: Option<(Shape, f64)>) {
        if self.gesture.is_none() {
            self.gesture = before;
        }
    }

    /// Whatever was taken let go: what the slider made is the outline, and what was before is
    /// kept to be undone.
    fn settle(&mut self) {
        if let Some(t) = self.trying.take() {
            // WHY no point chosen any more: the slider made the outline's points anew
            (self.shape, self.selected) = (Some(t), None);
        }
        if let Some(before) = self.gesture.take() {
            self.remember(before);
        }
    }

    /// The last change undone.
    fn undo(&mut self) {
        if let Some((shape, turn)) = self.history.pop() {
            (self.shape, self.turn, self.trying, self.gesture, self.dragging, self.selected) = (Some(shape), turn, None, None, None, None);
        }
    }

    /// What `what` makes of the outline as it was when its slider was taken, to be shown while
    /// it is held.
    // WHY from that, not from what was tried a frame before: a slider dragged passes many values
    // on its way, and each would work on what the one before made of it
    fn try_reshape(&mut self, what: Reshape) {
        let (settings, simplify) = (self.settings, self.simplify);
        self.trying = self.shape.as_ref().map(|s| match what {
            Reshape::Area => s.without_holes_below(settings.min_area),
            Reshape::Smoothing => s.smoothed(settings.smoothing, PER_MM, &simplify),
            Reshape::Simplify => s.simplified(&simplify),
        });
    }

    /// What the buttons would do at `p` (sheet mm, in the turned picture): left, near a line of
    /// the outline (within `reach` mm) where it runs straight, set that edge level or upright;
    /// right, in a hole or near its line, take the hole out or back in; at a point, drag it or
    /// take it out. None when nothing.
    fn aim_at(&self, p: Mm, reach: f64, shown: Option<&Outline>) -> Option<Aim> {
        let edge = shown.and_then(|o| {
            let near = std::iter::once(&o.outer).chain(&o.holes).map(|r| (outline::dist_to_ring(p, r), r)).filter(|(d, _)| *d <= reach).min_by(|a, b| a.0.total_cmp(&b.0));
            near.and_then(|(_, ring)| outline::edge_at(ring, p, EDGE_TOLERANCE, EDGE_LEAST))
        });
        let all = self.shown.as_ref();
        let hole = all.and_then(|s| s.all.holes.iter().zip(&s.out).find(|(h, _)| outline::point_in_ring(p, h) || outline::dist_to_ring(p, h) <= reach)).map(|(h, out)| (h.clone(), *out));
        let nearest = |points: &mut dyn Iterator<Item = Mm>| points.map(|j| (j, (j[0] - p[0]).hypot(j[1] - p[1]))).filter(|(_, d)| *d <= reach).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(j, _)| j);
        let joint = all.and_then(|s| nearest(&mut s.joints.iter().copied()));
        let handle = all.and_then(|s| s.chosen.as_ref()).and_then(|(_, hs)| nearest(&mut hs.iter().map(|(_, h)| *h)));
        let bezier = joint.and_then(|j| self.node_shown_at(j)).and_then(|at| self.shape.as_ref()?.node(at)).is_some_and(|n| !is_corner(n));
        // WHY no edge at a point or a handle: a click there chooses the point, a drag moves it
        let edge = edge.filter(|_| joint.is_none() && handle.is_none());
        (edge.is_some() || hole.is_some() || joint.is_some() || handle.is_some()).then(|| Aim { edge: edge.map(|e| (e, Aim::level(&e))), hole, joint, handle, bezier })
    }

    /// The node shown at `j` (sheet mm, turned).
    fn node_shown_at(&self, j: Mm) -> Option<At> {
        self.shape.as_ref()?.node_at(self.unturned(j))
    }

    /// The handle of the point chosen that is shown at `h` (sheet mm, turned).
    fn handle_shown_at(&self, h: Mm) -> Option<(At, Handle)> {
        let (_, handles) = self.shown.as_ref()?.chosen.as_ref()?;
        Some((self.selected?, handles.iter().find(|(_, q)| *q == h)?.0))
    }

    /// The point shown at `j` (sheet mm, turned) a corner when it is a Bezier point, a Bezier
    /// point when it is a corner; and chosen, so that its handles show.
    fn toggle_point(&mut self, j: Mm) {
        let Some(at) = self.node_shown_at(j) else { return };
        self.change(|w| {
            if let Some(s) = &mut w.shape {
                s.toggle(at);
            }
        });
        self.selected = Some(at);
    }

    /// The point shown at `j` (sheet mm, turned) taken out.
    fn take_out(&mut self, j: Mm) {
        let Some(at) = self.node_shown_at(j) else { return };
        self.change(|w| {
            if let Some(s) = &mut w.shape {
                s.take_out(at);
            }
        });
        self.selected = None;
    }

    /// The hole shown as `ring` taken out, or back in when it was out.
    fn toggle_hole(&mut self, ring: &[Mm]) {
        let Some(i) = self.shown.as_ref().and_then(|s| s.all.holes.iter().position(|h| h == ring)) else { return };
        self.change(|w| {
            if let Some(h) = w.shape.as_mut().and_then(|s| s.holes.get_mut(i)) {
                h.out = !h.out;
            }
        });
        self.selected = None;
    }

    /// The plugin's key for the name typed.
    fn key(&self) -> String {
        cnc_plugins::library::key_for(self.name.trim(), &|_| false)
    }

    /// The window's contents, as its step has it: the step's page, and below it the bar with all
    /// of its buttons.
    fn body(&mut self, ui: &mut egui::Ui, can_save_plugins: bool, has_plugin: &dyn Fn(&str) -> bool) -> Asked {
        let mut asked = Asked::Nothing;
        // WHY its own undo, not the drawing's: nothing done here is in the drawing yet. Not in a
        // text field, which undoes its own typing; with Ctrl too on a Mac, where ⌘ is the rule
        let undo = ui.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Key { key: egui::Key::Z, pressed: true, modifiers: m, .. } if (m.command || m.ctrl) && !m.shift && !m.alt)));
        if self.step == Step::Post && undo && !ui.ctx().wants_keyboard_input() {
            self.undo();
        }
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
                // WHY "Importieren", not "Speichern": the scanned outline goes into the drawing;
                // nothing is written to a file (but the plugin, when asked for)
                let label = if replaces { t!("Ersetzen und importieren") } else { t!("Importieren") };
                let tip = Tip::new(t!("Importieren"), t!("Legt den Umriss in Originalgröße in die Mitte der Zeichnung.")).when_disabled(why);
                if ui.add_enabled(ready, main_button(label)).tip(&tip).clicked() {
                    if let (Some(o), Some(s)) = (outline, &self.shape) {
                        let plugin = self.as_plugin.then(|| (self.name.trim().to_string(), self.key()));
                        // as `Outline::for_drawing`: the middle of its box at 0, y up
                        let c = o.middle();
                        let rings = s.taken(|p| {
                            let q = self.turned(p);
                            [q[0] - c[0], c[1] - q[1]]
                        });
                        asked = Asked::Take(Taken { rings, size: o.size(), plugin });
                    }
                }
                if step_button(ui, true, t!("Zurück"), Way::Back, false).tip(&Tip::new(t!("Zurück"), t!("Zurück zum Live-Bild, um neu zu erfassen"))).clicked() {
                    // WHY the turn too: the live picture has no slider to turn it back
                    (self.still, self.shape, self.trying, self.gesture, self.dragging, self.selected, self.turn) = (None, None, None, None, None, None, 0.0);
                    self.history.clear();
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
                let text = t!("Linksklick auf eine gerade Kante dreht das Bild, bis sie waagerecht oder senkrecht liegt. Rechtsklick in ein Loch oder auf seinen Rand nimmt es heraus, ein zweiter holt es zurück. Ein Punkt lässt sich ziehen, ein Klick zeigt seine Griffe, ein Doppelklick macht ihn zum Eck- oder Bezier-Punkt; Rechtsklick entfernt ihn.");
                ui.painter().layout(text, egui::FontId::proportional(13.0), crate::theme::ACCENT, width - 16.0)
            });
            let below = footer.as_ref().map_or(0.0, |g| g.size().y + 12.0);
            let room = Vec2::new(width, (ui.available_height() - below).max(200.0));
            let (rect, resp) = ui.allocate_exact_size(room, Sense::click_and_drag());
            self.picture_area(ui, rect, &resp, &state, outline);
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

    /// The picture in `rect`, with what lies over it, zoomed and moved as asked.
    fn picture_area(&mut self, ui: &mut egui::Ui, rect: Rect, resp: &egui::Response, state: &FeedState, outline: Option<&Outline>) {
        self.picture_ui(ui, rect, resp, state, outline);
        // WHY after the picture: whether a drag moves a point or the view is known there
        if let Some(fitted) = self.fitted(rect, state) {
            let before = self.view;
            self.navigate(ui, resp, fitted);
            if self.view != before {
                // the picture was drawn as it was before: once more as it is now
                ui.ctx().request_repaint();
            }
            self.whole_view_button(ui, rect);
            navigation_hint(ui, rect, self.step == Step::Post);
        }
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
        if resp.dragged() && self.dragging.is_none() {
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
            if let (Some(o), Some(shown)) = (outline, &self.shown) {
                let out: Vec<&[Mm]> = shown.all.holes.iter().zip(&shown.out).filter(|(_, out)| **out).map(|(h, _)| h.as_slice()).collect();
                preview::paint_outline(&painter, o, &to_screen, &out);
                preview::paint_joints(&painter, &shown.joints, &to_screen);
                preview::paint_circles(&painter, &shown.circles, &to_screen);
                if let Some((node, handles)) = &shown.chosen {
                    preview::paint_chosen(&painter, *node, &handles.iter().map(|(_, h)| *h).collect::<Vec<_>>(), &to_screen);
                }
            }
            if self.still.is_some() {
                let to_sheet = |at: Pos2| [lo[0] + ((at.x - shown.left()) / k) as f64, lo[1] + ((at.y - shown.top()) / k) as f64];
                let reach = (EDGE_REACH / k) as f64;
                // a drag begun on a handle of the point chosen moves the handle, on a point the
                // point (and chooses it), any other the view
                if resp.drag_started_by(egui::PointerButton::Primary) {
                    let origin = ui.input(|i| i.pointer.press_origin());
                    let aim = origin.and_then(|at| self.aim_at(to_sheet(at), reach, outline));
                    let handle = aim.as_ref().and_then(|a| a.handle).and_then(|h| self.handle_shown_at(h)).map(|(at, which)| Dragging::Handle(at, which));
                    let node = aim.as_ref().and_then(|a| a.joint).and_then(|j| self.node_shown_at(j)).map(Dragging::Node);
                    if let Some(grabbed) = handle.or(node) {
                        self.begin(self.state());
                        if let Dragging::Node(at) = grabbed {
                            self.selected = Some(at);
                        }
                        self.dragging = Some(grabbed);
                    }
                }
                if let Some(grabbed) = self.dragging {
                    if let Some(at) = resp.interact_pointer_pos() {
                        let p = self.unturned(to_sheet(at));
                        match (&mut self.shape, grabbed) {
                            (Some(s), Dragging::Node(v)) => s.set(v, p),
                            (Some(s), Dragging::Handle(v, which)) => s.set_handle(v, which, p),
                            _ => {}
                        }
                    }
                    ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
                    if !resp.dragged() {
                        self.dragging = None;
                        self.settle();
                    }
                }
                let hover = resp.hover_pos().filter(|_| self.dragging.is_none());
                let aim = hover.and_then(|at| self.aim_at(to_sheet(at), reach, outline));
                if let (Some(aim), Some(at)) = (&aim, hover) {
                    preview::paint_aim(&painter, aim, &to_screen, at);
                    ctx.set_cursor_icon(aim.cursor());
                }
                // WHY not while a slider is held: what is shown is then only tried
                let free = self.trying.is_none();
                if free && resp.double_clicked() {
                    if let Some(j) = aim.as_ref().and_then(|a| a.joint) {
                        self.toggle_point(j);
                    }
                } else if free && resp.clicked() {
                    // a click on a point chooses it, anywhere else lets it go; on a straight edge
                    // it also sets the edge straight
                    match aim.as_ref().map(|a| (a.handle, a.joint, &a.edge)) {
                        Some((Some(_), _, _)) => {}
                        Some((None, Some(j), _)) => self.selected = self.node_shown_at(j),
                        Some((None, None, Some((edge, _)))) => {
                            let by = Aim::correction(edge);
                            self.selected = None;
                            self.change(|w| w.turn = wrapped(w.turn + by));
                        }
                        _ => self.selected = None,
                    }
                }
                if let Some(aim) = aim.filter(|_| free) {
                    if resp.secondary_clicked() {
                        // WHY the point first: it is the smaller, more exact aim of the two
                        match (aim.joint, &aim.hole) {
                            (Some(j), _) => self.take_out(j),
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
            ui.add(add).tip(&Tip::new(label, help))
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
    fn preview_settings_ui(&mut self, ui: &mut egui::Ui, outline: Option<&Outline>, slider: &dyn Fn(&mut egui::Ui, String, String, egui::Slider) -> egui::Response) {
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
        drop(slider(ui, t!("Schwelle"), t!("Dunkler als dieser Wert ist Gegenstand, heller ist Papier. Höher nehmen, wenn helle Stellen des Gegenstands fehlen; niedriger, wenn Schatten mitgenommen werden."), egui::Slider::new(&mut self.settings.threshold, 0..=255)));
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
    fn post_settings_ui(&mut self, ui: &mut egui::Ui, outline: Option<&Outline>, can_save_plugins: bool, has_plugin: &dyn Fn(&str) -> bool, slider: &dyn Fn(&mut egui::Ui, String, String, egui::Slider) -> egui::Response) {
        let before = self.state();
        let area = slider(ui, t!("Minimale Fläche"), t!("Löcher, die kleiner sind, fallen heraus: Krümel, Staub, Reste eines Schattens. Es wirkt auf den Umriss, wie er jetzt ist; ein kleinerer Wert holt nichts zurück, das tut nur Rückgängig."), crate::widgets::unit_field::length_slider(&mut self.settings.min_area, 0.0..=500.0, 0, true).logarithmic(true));
        let smoothing = slider(ui, t!("Glättung"), t!("Glättet den Umriss, wie er jetzt ist, mit allen Änderungen: Zacken, die kürzer sind, verschwinden, Ecken werden rund. Was geglättet ist, bleibt es; ein kleinerer Wert macht es nicht wieder eckig, das tut nur Rückgängig."), crate::widgets::unit_field::length_slider(&mut self.settings.smoothing, 0.0..=5.0, 1, false));
        let turn = slider(ui, t!("Drehung"), t!("Dreht das Bild mit dem Umriss, falls der Gegenstand nicht ganz gerade lag. Es dreht nur: Jeder Punkt bleibt, wo er auf dem Gegenstand ist."), egui::Slider::new(&mut self.turn, -180.0..=180.0).suffix(" °").max_decimals(1));
        let simple = slider(ui, t!("Vereinfachen"), t!("Macht den Umriss, wie er jetzt ist, mit allen Änderungen zu einem Bezier-Pfad aus geraden Linien und Bögen: Was fast gerade ist, wird gerade, was fast rund ist, ein Bogen, und ein ganz runder Rand ein Kreis (mit ⌀ markiert). Der Wert ist, wie weit er höchstens abweichen darf: größer, weniger Punkte. Ein kleinerer Wert holt keine Punkte zurück, das tut nur Rückgängig."), crate::widgets::unit_field::length_slider(&mut self.simplify.tolerance, 0.05..=2.0, 2, false).logarithmic(true));
        if self.shape.is_some() {
            let what = [(area, Reshape::Area), (smoothing, Reshape::Smoothing), (simple, Reshape::Simplify)].into_iter().find(|(r, _)| r.changed()).map(|(_, what)| what);
            if what.is_some() || turn.changed() {
                self.begin(before);
            }
            if let Some(what) = what {
                self.try_reshape(what);
                ui.ctx().request_repaint();
            }
        }
        if !ui.input(|i| i.pointer.any_down()) {
            self.settle();
        }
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

/// What is shown of the outline, turned with the picture (sheet mm).
struct Shown {
    /// The outline with all its holes, the ones taken out too.
    all: Outline,
    /// Of each hole, whether it is taken out.
    out: Vec<bool>,
    /// The points of its paths, on the still: of the outer ring and the holes not taken out.
    joints: Vec<Mm>,
    /// Its edges that are circles (but holes taken out): their centres and radii.
    circles: Vec<(Mm, f64)>,
    /// The point chosen, and its handles (those not on it).
    chosen: Option<(Mm, Vec<(Handle, Mm)>)>,
}

/// What is being dragged on the still.
#[derive(Clone, Copy)]
enum Dragging {
    Node(At),
    Handle(At, Handle),
}

/// What a slider on the still does to the outline.
#[derive(Clone, Copy)]
enum Reshape {
    Area,
    Smoothing,
    Simplify,
}

/// How near the outline the pointer is to take its edge (screen points).
const EDGE_REACH: f32 = 8.0;
/// How far an edge's points may be off its straight line (mm): above the outline's own wobble
/// (a quarter mm to a pixel, smoothed), below a corner's rounding.
const EDGE_TOLERANCE: f64 = 0.4;
/// The shortest edge (mm): shorter, the line through it says too little of how the object lies.
const EDGE_LEAST: f64 = 5.0;

/// `degrees` as the turn slider has it, -180 to 180.
fn wrapped(degrees: f64) -> f64 {
    (degrees + 180.0).rem_euclid(360.0) - 180.0
}

/// The pixel-by-pixel mean of pictures of one size.
fn mean(pictures: &[Arc<Gray>]) -> Gray {
    let first = &pictures[0];
    let pixels = (0..first.pixels.len()).map(|i| (pictures.iter().map(|g| g.pixels.get(i).copied().unwrap_or(255) as u32).sum::<u32>() / pictures.len() as u32) as u8).collect();
    Gray { width: first.width, height: first.height, pixels }
}

/// How the picture is zoomed and moved, at its bottom right: that a scroll zooms here, and not
/// moves as in the drawing, is not to be guessed. With `undo`, the keys that undo too.
fn navigation_hint(ui: &egui::Ui, picture: Rect, undo: bool) {
    let painter = ui.painter().with_clip_rect(picture);
    let mut text = t!("Scrollen: zoomen · Ziehen: verschieben");
    if undo {
        // WHY here: the window has no menu that would say it
        let keys = if cfg!(target_os = "macos") { "⌘Z".to_string() } else { format!("{}Z", t!("Strg+")) };
        text = format!("{text} · {}", t!("%{keys}: rückgängig", keys = keys));
    }
    let galley = painter.layout_no_wrap(text, egui::FontId::proportional(12.0), Color32::WHITE);
    let at = egui::Align2::RIGHT_BOTTOM.anchor_size(picture.right_bottom() - Vec2::splat(10.0), galley.size());
    painter.rect_filled(at.expand(4.0), 3.0, Color32::from_black_alpha(170));
    painter.galley(at.min, galley, Color32::WHITE);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where the pieces of the outline shown meet.
    fn joints(window: &ScanWindow) -> Vec<Mm> {
        window.shown.as_ref().map(|s| s.joints.clone()).unwrap_or_default()
    }

    /// The point of `points` furthest to the top left.
    fn top_left(points: &[Mm]) -> Mm {
        points.iter().copied().min_by(|a, b| (a[0] + a[1]).total_cmp(&(b[0] + b[1]))).unwrap()
    }

    fn near(a: Mm, b: Mm, within: f64) -> bool {
        (a[0] - b[0]).hypot(a[1] - b[1]) < within
    }

    #[test]
    fn the_outline_is_found_live_and_simplified_on_the_still() {
        // the whole page drawn straight, white, with a dark 60 × 120 mm block in the middle
        let mut page = block_page();
        // and a square hole of 20 mm in it
        for y in (130.0 * PER_MM) as usize..(150.0 * PER_MM) as usize {
            for x in (95.0 * PER_MM) as usize..(115.0 * PER_MM) as usize {
                page.pixels[y * page.width + x] = 240;
            }
        }
        let mut window = ScanWindow::new(&egui::Context::default(), Default::default());
        window.flat = Some((Shot { number: 1, gray: Arc::new(page) }, 20, 0.3));
        window.step = Step::Preview;
        let [ow, oh] = window.outline().expect("found live").size();
        assert!((ow - 60.0).abs() < 1.0 && (oh - 120.0).abs() < 1.0, "{ow} × {oh}");
        assert!(joints(&window).is_empty(), "live, the outline as traced");
        window.step = Step::Post;
        assert_eq!(window.outline().expect("found, simplified").holes.len(), 1);
        assert_eq!(joints(&window).len(), 8, "the block's corners and its hole's");
        // the hole taken out: no corners of it, and still shown, to be taken back in
        let hole = window.shown.as_ref().unwrap().all.holes[0].clone();
        window.toggle_hole(&hole);
        assert_eq!(window.outline().expect("found").holes.len(), 0);
        assert_eq!(joints(&window).len(), 4);
        assert_eq!(window.shown.as_ref().unwrap().all.holes.len(), 1);
        // a corner of the block taken out with a right click: three left, and a finer
        // simplifying does not bring it back
        window.take_out(top_left(&joints(&window)));
        window.outline();
        assert_eq!(joints(&window).len(), 3);
        window.simplify.tolerance = 0.1;
        window.try_reshape(Reshape::Simplify);
        window.settle();
        window.outline();
        assert_eq!(joints(&window).len(), 3);
    }

    #[test]
    fn the_sliders_work_on_the_outline_as_changed_never_on_the_picture() {
        let mut window = ScanWindow::new(&egui::Context::default(), Default::default());
        window.still = Some(Shot { number: 1, gray: Arc::new(block_page()) });
        window.step = Step::Post;
        window.outline();
        let corners = joints(&window);
        assert_eq!(corners.len(), 4);
        // one corner dragged out, the one across taken out
        let a = top_left(&corners);
        let to = [a[0] - 6.0, a[1] - 4.0];
        let at = window.shape.as_ref().unwrap().node_at(a).unwrap();
        window.shape.as_mut().unwrap().set(at, to);
        window.take_out(corners.iter().copied().max_by(|p, q| (p[0] + p[1]).total_cmp(&(q[0] + q[1]))).unwrap());
        // the picture gone: nothing of it may be used once the outline is there
        window.still = Some(Shot { number: 2, gray: Arc::new(Gray { width: 1, height: 1, pixels: vec![240] }) });
        window.settings.smoothing = 1.0;
        window.try_reshape(Reshape::Smoothing);
        window.settle();
        window.simplify.tolerance = 0.5;
        window.try_reshape(Reshape::Simplify);
        window.settle();
        window.settings.min_area = 100.0;
        window.try_reshape(Reshape::Area);
        window.settle();
        window.outline().expect("the outline as changed");
        let now = joints(&window);
        assert_eq!(now.len(), 3, "the corner taken out stays out: {now:?}");
        assert!(now.iter().any(|j| near(*j, to, 0.2)), "the corner dragged stays where it was put: {to:?} in {now:?}");
    }

    #[test]
    fn command_z_undoes_the_changes_in_the_window_one_by_one() {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx, false);
        let mut window = ScanWindow::new(&ctx, Default::default());
        window.still = Some(Shot { number: 1, gray: Arc::new(block_page()) });
        window.step = Step::Post;
        window.outline();
        let mut states = vec![window.state().unwrap()];
        window.take_out(top_left(&joints(&window)));
        states.push(window.state().unwrap());
        window.change(|w| w.turn = 12.0);
        states.push(window.state().unwrap());
        // a slider: what it was before it was taken is kept, once it is let go
        let before = window.state();
        window.settings.smoothing = 4.0;
        window.begin(before);
        window.try_reshape(Reshape::Smoothing);
        window.settle();
        assert_ne!(window.state().as_ref(), states.last(), "smoothing changed it");
        let mut z = |modifiers: egui::Modifiers| {
            let key = egui::Event::Key { key: egui::Key::Z, physical_key: None, pressed: true, repeat: false, modifiers };
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1200.0, 800.0))), events: vec![key], ..Default::default() };
            let _ = ctx.run(input, |ctx| drop(window.show(ctx, false, &|_| false)));
            window.state().unwrap()
        };
        assert_eq!(z(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT), z(egui::Modifiers::NONE), "⇧⌘Z and Z alone undo nothing");
        assert_eq!(z(egui::Modifiers::COMMAND), states[2], "the smoothing undone");
        assert_eq!(z(egui::Modifiers::COMMAND), states[1], "the turn");
        assert_eq!(z(egui::Modifiers::CTRL), states[0], "the point, with Ctrl too");
        assert_eq!(z(egui::Modifiers::COMMAND), states[0], "nothing left to undo");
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
    fn a_point_dragged_stays_where_it_is_let_go_and_the_view_does_not_move() {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx, false);
        let mut window = ScanWindow::new(&ctx, Default::default());
        let page = block_page();
        window.still = Some(Shot { number: 1, gray: Arc::new(page) });
        window.step = Step::Post;
        let rect = Rect::from_min_size(Pos2::new(10.0, 10.0), Vec2::new(600.0, 760.0));
        let frame = |window: &mut ScanWindow, events: Vec<egui::Event>| {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 800.0))), events, ..Default::default() };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let outline = window.outline();
                    let resp = ui.allocate_rect(rect, Sense::click_and_drag());
                    window.picture_area(ui, rect, &resp, &FeedState::Starting, outline.as_ref());
                });
            });
        };
        frame(&mut window, vec![]);
        // the block's top left corner, on the screen
        let (lo, hi) = sheet::page();
        let (shown, k) = preview::fit(rect, [(hi[0] - lo[0]) as f32, (hi[1] - lo[1]) as f32]);
        let corner = top_left(&joints(&window));
        let at = Pos2::new(shown.left() + (corner[0] - lo[0]) as f32 * k, shown.top() + (corner[1] - lo[1]) as f32 * k);
        let press = |down: bool, at: Pos2| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: down, modifiers: Default::default() };
        frame(&mut window, vec![egui::Event::PointerMoved(at)]);
        frame(&mut window, vec![press(true, at)]);
        for dx in [5.0, 15.0, 30.0] {
            frame(&mut window, vec![egui::Event::PointerMoved(at + Vec2::new(dx, 0.0))]);
        }
        frame(&mut window, vec![press(false, at + Vec2::new(30.0, 0.0))]);
        frame(&mut window, vec![]);
        assert!(window.view.whole(), "the view stays: {:?}", window.view);
        let to = [corner[0] + 30.0 / k as f64, corner[1]];
        let now = joints(&window);
        assert!(now.iter().any(|j| near(*j, to, 0.01)), "the point is where it was let go: {to:?} in {now:?}");
        assert!(!now.iter().any(|j| near(*j, corner, 0.01)), "and no more where it was");
        assert_eq!(now.len(), 4, "the others stay");
        assert_eq!(window.history.len(), 1, "the drag, to be undone");
        // a right click on it takes it out, as any other
        let there = at + Vec2::new(30.0, 0.0);
        let right = |down: bool| egui::Event::PointerButton { pos: there, button: egui::PointerButton::Secondary, pressed: down, modifiers: Default::default() };
        frame(&mut window, vec![egui::Event::PointerMoved(there)]);
        frame(&mut window, vec![right(true)]);
        frame(&mut window, vec![right(false)]);
        frame(&mut window, vec![]);
        assert_eq!(joints(&window).len(), 3, "taken out");
    }

    #[test]
    fn a_click_shows_a_points_handles_a_double_click_makes_it_a_bezier_point_and_a_round_hole_is_a_circle() {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx, false);
        let mut window = ScanWindow::new(&ctx, Default::default());
        // the block with a round hole of 10 mm radius in it
        let mut page = block_page();
        for y in (100.0 * PER_MM) as usize..(140.0 * PER_MM) as usize {
            for x in (85.0 * PER_MM) as usize..(125.0 * PER_MM) as usize {
                if ((x as f64 + 0.5) / PER_MM - 105.0).hypot((y as f64 + 0.5) / PER_MM - 120.0) < 10.0 {
                    page.pixels[y * page.width + x] = 240;
                }
            }
        }
        window.still = Some(Shot { number: 1, gray: Arc::new(page) });
        window.step = Step::Post;
        let rect = Rect::from_min_size(Pos2::new(10.0, 10.0), Vec2::new(600.0, 760.0));
        let frame = |window: &mut ScanWindow, events: Vec<egui::Event>| {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 800.0))), events, ..Default::default() };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let outline = window.outline();
                    let resp = ui.allocate_rect(rect, Sense::click_and_drag());
                    window.picture_area(ui, rect, &resp, &FeedState::Starting, outline.as_ref());
                });
            });
        };
        frame(&mut window, vec![]);
        // the hole shown as a circle, so the person sees it before it is taken into the drawing
        let circles = window.shown.as_ref().unwrap().circles.clone();
        assert!(circles.len() == 1 && near(circles[0].0, [105.0, 120.0], 0.2) && (circles[0].1 - 10.0).abs() < 0.2, "{circles:?}");
        assert_eq!(joints(&window).len(), 4, "a circle has no points to drag");
        let (lo, hi) = sheet::page();
        let (shown, k) = preview::fit(rect, [(hi[0] - lo[0]) as f32, (hi[1] - lo[1]) as f32]);
        let screen = |p: Mm| Pos2::new(shown.left() + (p[0] - lo[0]) as f32 * k, shown.top() + (p[1] - lo[1]) as f32 * k);
        let press = |down: bool, at: Pos2| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: down, modifiers: Default::default() };
        // a click on a corner chooses it: no handles to show
        let corner = top_left(&joints(&window));
        let at = screen(corner);
        frame(&mut window, vec![egui::Event::PointerMoved(at)]);
        frame(&mut window, vec![press(true, at)]);
        frame(&mut window, vec![press(false, at)]);
        frame(&mut window, vec![]);
        let chosen = window.shown.as_ref().unwrap().chosen.clone();
        assert!(matches!(&chosen, Some((p, hs)) if near(*p, corner, 1e-9) && hs.is_empty()), "{chosen:?}");
        // a double click makes it a Bezier point: two handles shown
        frame(&mut window, vec![press(true, at)]);
        frame(&mut window, vec![press(false, at)]);
        frame(&mut window, vec![]);
        let (_, handles) = window.shown.as_ref().unwrap().chosen.clone().expect("still chosen");
        assert_eq!(handles.len(), 2, "a Bezier point now");
        assert_eq!(window.history.len(), 1, "to be undone");
        // its out handle dragged: the in handle turns with it, opposite, and the point stays
        let (_, out) = *handles.iter().find(|(which, _)| matches!(which, Handle::Out)).unwrap();
        let from = screen(out);
        frame(&mut window, vec![egui::Event::PointerMoved(from)]);
        frame(&mut window, vec![press(true, from)]);
        for d in [5.0, 15.0, 25.0] {
            frame(&mut window, vec![egui::Event::PointerMoved(from + Vec2::new(d, -d))]);
        }
        frame(&mut window, vec![press(false, from + Vec2::new(25.0, -25.0))]);
        frame(&mut window, vec![]);
        let node = window.shape.as_ref().unwrap().outer.nodes().iter().copied().find(|n| near(n.pos, corner, 1e-9)).expect("the point stays");
        let to = [out[0] + 25.0 / k as f64, out[1] - 25.0 / k as f64];
        assert!(near(node.cp_out, to, 0.01), "the handle where it was let go: {to:?} {node:?}");
        let (a, b) = ([node.cp_out[0] - node.pos[0], node.cp_out[1] - node.pos[1]], [node.cp_in[0] - node.pos[0], node.cp_in[1] - node.pos[1]]);
        assert!((a[0] * b[1] - a[1] * b[0]).abs() < 1e-6 && a[0] * b[0] + a[1] * b[1] < 0.0, "the other opposite: {node:?}");
        assert_eq!(window.history.len(), 2);
        // a double click again: a corner, its handles on it
        frame(&mut window, vec![egui::Event::PointerMoved(at)]);
        for _ in 0..30 {
            frame(&mut window, vec![]);
        }
        frame(&mut window, vec![press(true, at)]);
        frame(&mut window, vec![press(false, at)]);
        frame(&mut window, vec![press(true, at)]);
        frame(&mut window, vec![press(false, at)]);
        frame(&mut window, vec![]);
        assert!(window.shape.as_ref().unwrap().outer.nodes().iter().all(is_corner), "a corner again");
        // the picture taken: the path as shown, and the circle
        let rings = window.shape.as_ref().unwrap().taken(|p| p);
        assert!(matches!(rings.as_slice(), [Ring::Path(n), Ring::Circle { .. }] if n.len() == 4), "{rings:?}");
    }

    #[test]
    fn turning_only_turns_every_point_about_the_middle() {
        let mut window = ScanWindow::new(&egui::Context::default(), Default::default());
        // a block with a notch, so that it has more than four corners; one taken out, one moved
        let mut page = block_page();
        for y in (120.0 * PER_MM) as usize..(140.0 * PER_MM) as usize {
            for x in (75.0 * PER_MM) as usize..(90.0 * PER_MM) as usize {
                page.pixels[y * page.width + x] = 240;
            }
        }
        window.still = Some(Shot { number: 1, gray: Arc::new(page) });
        window.step = Step::Post;
        window.outline();
        let corners = joints(&window);
        assert!(corners.len() >= 7, "{corners:?}");
        window.take_out(top_left(&corners));
        window.outline();
        let other = joints(&window)[2];
        let at = window.shape.as_ref().unwrap().node_at(other).unwrap();
        window.shape.as_mut().unwrap().set(at, [other[0] + 3.0, other[1] - 2.0]);
        let outline = window.outline().unwrap();
        let before = joints(&window);
        for degrees in [30.0, -12.5, 90.0] {
            window.turn = degrees;
            let turned = window.outline().unwrap();
            let now = joints(&window);
            assert_eq!(now.len(), before.len(), "at {degrees}°, no point falls out");
            for (j, n) in before.iter().zip(&now) {
                assert!(near(outline::turn(*j, sheet::middle(), degrees), *n, 1e-9), "at {degrees}°, {j:?} only turned: {n:?}");
            }
            assert_eq!(turned.outer.len(), outline.outer.len(), "the outline only turned");
            assert!(outline.outer.iter().zip(&turned.outer).all(|(a, b)| near(outline::turn(*a, sheet::middle(), degrees), *b, 1e-9)));
        }
    }

    /// The whole page drawn straight, white, with a dark 60 × 120 mm block in the middle.
    fn block_page() -> Gray {
        let (w, h) = ((sheet::WIDTH * PER_MM).round() as usize, (sheet::HEIGHT * PER_MM).round() as usize);
        let mut page = Gray { width: w, height: h, pixels: vec![240; w * h] };
        for y in (88.5 * PER_MM) as usize..(208.5 * PER_MM) as usize {
            for x in (75.0 * PER_MM) as usize..(135.0 * PER_MM) as usize {
                page.pixels[y * w + x] = 40;
            }
        }
        page
    }

    #[test]
    fn the_still_is_the_mean_of_the_pictures_against_the_cameras_noise() {
        let g = |v: u8| Arc::new(Gray { width: 2, height: 1, pixels: vec![v, 255 - v] });
        let m = mean(&[g(10), g(20), g(30)]);
        assert_eq!(m.pixels, vec![20, 235]);
    }
}
