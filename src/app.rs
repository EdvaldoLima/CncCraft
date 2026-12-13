//! The main window: design tools on the left, the 2D/3D view in the middle and the
//! toolpath tools on the right.

mod agent;
mod agent_script;
mod outlines;
mod plugin_gallery;
mod plugin_window;
mod plugins;
mod recalc;
mod cursor;
mod demo;
mod update;
// The geometric constraints each live in their own file under `constraints/`, but stay direct
// children of `app` (via `#[path]`) so their `super::` still reaches the main window's state.
#[path = "app/constraints/distance.rs"]
mod distance;
#[path = "app/constraints/align.rs"]
mod align;
#[path = "app/constraints/on_line.rs"]
mod on_line;
#[path = "app/constraints/tangent.rs"]
mod tangent;
#[path = "app/constraints/fix.rs"]
mod fix;
#[path = "app/constraints/text_fit.rs"]
mod text_fit;
#[path = "app/constraints/offset.rs"]
mod offset;
// Each design tool lives in its own file under `tools/`, again a direct child of `app` (via
// `#[path]`) for the same reason.
#[path = "app/tools/pattern.rs"]
mod pattern;
#[path = "app/tools/pattern_rect.rs"]
mod pattern_rect;
#[path = "app/tools/pattern_circle.rs"]
mod pattern_circle;
#[path = "app/tools/arrange.rs"]
mod arrange;
#[path = "app/tools/group.rs"]
mod grouping;
#[path = "app/tools/guides.rs"]
mod guides;
#[path = "app/tools/vector_ops/mod.rs"]
mod vector_ops;
#[path = "dialogs/mod.rs"]
pub(crate) mod dialogs;
use dialogs::{dialog_buttons, dialog_group};
mod fields;
mod gcode_highlight;
mod gcode_overlay;
mod image_tools;
mod input;
pub(crate) mod icons;
mod importing;
mod layers_ui;
mod layout;
mod menus;
mod menu_drive;
pub(crate) mod navigation;
mod script;
mod script_ui;
mod presenter;
mod text_overlay;
pub(crate) mod toolbar_switch;
pub(crate) use text_overlay::Slot as OverlaySlot;
mod selftest;
mod selftest_vector_ops;
mod shortcuts;
mod spline_deco;
mod polyline_selection;
pub(crate) mod tooltip;
mod variables;
mod file_ask;
mod scan;
mod object_ops;
mod clipboard;
mod preview;
mod project_io;
mod start_page;

pub(crate) use icons::Icon;
use icons::icon_button_tip;
use tooltip::{Tip, WithTip};
use layout::ToolForm;

use shortcuts::Action;

use crate::control;

use crate::gcode;
use crate::geom::{dist, Item, Pt};
use crate::decorations::sheet;
use crate::sim::{self, Camera, HeightMap};
use crate::materials::{Material, MaterialLibrary};
use crate::tools::{Tool, ToolKind, ToolLibrary};
use crate::toolpath::{default_toolpath, Clearing, Datum, Job, Move, Side, Strategy, Toolpath, ZZero};
use crate::theme::{ink, muted, canvas, separator, ACCENT, ACCENT_DEEP, CONSTRAINT, INK, MUTED, PRIMARY, SELECT};
use egui::{Align2, Color32, FontId, Pos2, Rect, Response, Sense, Stroke, Vec2};
use shape_edit::{
    handle_point, ops, selection_bounds, Circle, Draw, Editable, Editor as ShapeEditor, Ellipse, Flip, Gesture, Guid, Handle, Outcome, Path, Polygon,
    Rect as RectShape, Shape, SnapKind, Snapping, Text, Tool as EditTool, View,
};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc;

/// The developer trace of the compute queue (`CNCCRAFT_TRACE_COMPUTE=1`): who asks for a recompute,
/// when jobs start and land and how long each toolpath and band takes, with milliseconds since
/// start. Silent unless the variable is set; the message is only built when it is.
pub(crate) fn trace_compute(msg: impl FnOnce() -> String) {
    static START: std::sync::OnceLock<Option<std::time::Instant>> = std::sync::OnceLock::new();
    if let Some(t0) = START.get_or_init(|| std::env::var("CNCCRAFT_TRACE_COMPUTE").is_ok().then(std::time::Instant::now)) {
        eprintln!("[{:>8.1} ms] {}", t0.elapsed().as_secs_f64() * 1000.0, msg());
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DrawTool {
    Select,
    NodeEdit,
    Polyline,
    Spline,
    /// A slot: drawn like a polyline (its centre-line), milled as the swept capsule.
    Slot,
    Rect,
    Circle,
    Arc,
    Ellipse,
    Polygon,
    Text,
    /// A shape plugin, the one in `App::plugin_tool`.
    Plugin,
    /// Vector operations (their own group in the tool column, see `vector_ops`).
    Trim,
    Erase,
    Connect,
    Blend,
    FilletOuter,
    FilletInner,
    Chamfer,
    /// Tools that work on the object clicked (see `object_ops`).
    MirrorH,
    MirrorV,
    /// A quarter turn about the object's middle, anticlockwise (left) or clockwise (right).
    RotateLeft,
    RotateRight,
    Curves,
    Array,
    /// The circular pattern: a shape, then its centre (see `array_circle`).
    ArrayCircle,
    Ungroup,
}

impl DrawTool {
    /// One of the vector operations (they work on vectors by clicking, see `vector_ops`).
    fn is_vector_op(self) -> bool {
        matches!(self, DrawTool::Trim | DrawTool::Erase | DrawTool::Connect | DrawTool::Blend | DrawTool::FilletOuter | DrawTool::FilletInner | DrawTool::Chamfer)
    }

    fn tip(&self) -> String {
        match self {
            DrawTool::Select => t!("Auswählen und verschieben"),
            DrawTool::NodeEdit => t!("Knoten bearbeiten (Punkte ziehen, Doppelklick fügt ein, Entf löscht)"),
            DrawTool::Polyline => t!("Linie / Polylinie zeichnen (Doppelklick oder Enter beendet)"),
            DrawTool::Spline => t!("Spline zeichnen (Doppelklick oder Enter beendet, Klick auf Anfang schließt)"),
            DrawTool::Slot => t!("Langloch zeichnen: Mittellinie wie eine Linie (Doppelklick oder Enter beendet); Radius unter „Eigenschaften“"),
            DrawTool::Rect => t!("Rechteck zeichnen"),
            DrawTool::Circle => t!("Kreis zeichnen"),
            DrawTool::Arc => t!("Kreissegment zeichnen"),
            DrawTool::Ellipse => t!("Ellipse zeichnen"),
            DrawTool::Polygon => t!("Polygon zeichnen"),
            DrawTool::Text => t!("Text einfügen"),
            DrawTool::Plugin => t!("Plugin-Form einfügen"),
            DrawTool::Trim => t!("Trennen: einen Vektor anklicken, er wird an jeder Kreuzung mit anderen Vektoren geteilt"),
            DrawTool::Erase => t!("Löschen: einen Vektor anklicken, er wird gelöscht"),
            DrawTool::Connect => t!("Verbinden: zwei Punkte nacheinander anklicken, sie werden mit einer Linie verbunden"),
            DrawTool::Blend => t!("Übergang: ein offenes Ende anklicken, dann ein anderes Ende oder einen Punkt; dazwischen entsteht eine weiche Kurve"),
            DrawTool::FilletOuter => t!("Ohr: eine Ecke anklicken, sie bekommt einen Kreis um den Eckpunkt (Radius links, jederzeit änderbar)"),
            DrawTool::FilletInner => t!("Abrunden: eine Ecke anklicken, sie wird abgerundet (Radius links, jederzeit änderbar)"),
            DrawTool::Chamfer => t!("Fase: eine Ecke anklicken, sie wird gerade abgeschnitten (Länge jederzeit änderbar)"),
            DrawTool::MirrorH => t!("Waagrecht spiegeln: eine Form anklicken"),
            DrawTool::MirrorV => t!("Senkrecht spiegeln: eine Form anklicken"),
            DrawTool::RotateLeft => t!("90° nach links drehen: eine Form anklicken"),
            DrawTool::RotateRight => t!("90° nach rechts drehen: eine Form anklicken"),
            DrawTool::Curves => t!("In Kurven umwandeln: eine Form anklicken"),
            DrawTool::Array => t!("Vervielfältigen: eine Form anklicken"),
            DrawTool::ArrayCircle => t!("Kreismuster: eine Form anklicken, dann den Mittelpunkt"),
            DrawTool::Ungroup => t!("Gruppe auflösen: eine Gruppe anklicken"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ViewMode {
    TwoD,
    ThreeD,
}

/// What a copy carries: the shapes with their own sizes and level/upright constraints (never a
/// constraint that ties a shape to another shape or to the plate), and the toolpaths that cut
/// them.
#[derive(Clone, Default)]
struct Clip {
    items: Vec<Item>,
    /// The relations that come along (see `make_clip`).
    cons: shape_edit::ConstraintSet,
    toolpaths: Vec<Toolpath>,
    /// The variables as they were where it was copied: what a formula gave there, for a document
    /// that can't work it out (see `Document::settle_pasted`).
    vars: shape_edit::Resolved,
    /// The unit of the document it was copied from: its formulas are written in it (#40).
    unit: shape_edit::units::Unit,
}

impl Clip {
    fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Why the clip can't go into a document of `unit`, if it can't.
    // WHY refused, not converted: a formula's text ("3/4", "platte_d / 2") means a length in its
    // document's unit; turned into the other one it would silently mean something else (#40)
    fn refused_in(&self, unit: shape_edit::units::Unit) -> Option<String> {
        use shape_edit::units::Unit;
        match (self.unit, unit) {
            (Unit::Inch, Unit::Mm) => Some(t!("Die kopierten Elemente stammen aus einem Zoll-Dokument; dieses Dokument rechnet in mm. Einfügen geht nur zwischen Dokumenten mit derselben Einheit.")),
            (Unit::Mm, Unit::Inch) => Some(t!("Die kopierten Elemente stammen aus einem mm-Dokument; dieses Dokument rechnet in Zoll. Einfügen geht nur zwischen Dokumenten mit derselben Einheit.")),
            _ => None,
        }
    }
}

#[cfg(test)]
mod clip_tests {
    use super::*;
    use shape_edit::units::Unit;

    #[test]
    fn a_clip_goes_only_into_a_document_of_its_own_unit() {
        rust_i18n::set_locale("de");
        let inch = Clip { unit: Unit::Inch, ..Default::default() };
        assert!(inch.refused_in(Unit::Inch).is_none());
        assert!(inch.refused_in(Unit::Mm).is_some_and(|why| why.contains("Zoll-Dokument")));
        let mm = Clip::default();
        assert!(mm.refused_in(Unit::Mm).is_none());
        assert!(mm.refused_in(Unit::Inch).is_some_and(|why| why.contains("mm-Dokument")));
    }
}

/// What the preview simulates: all toolpaths or the visible ones.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum PreviewScope {
    All,
    Visible,
}

/// What the export writes: all toolpaths or the visible ones. When the visible ones need more than one tool, the export asks whether
/// everything goes into one file or each tool gets its own (see `toolgroups`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum OutputScope {
    All,
    Visible,
}

/// What waits for the answer to "save the changes first?": closing the program, or something
/// that replaces the document.
#[derive(Clone, PartialEq, Debug)]
pub(crate) enum Pending {
    Close,
    NewJob,
    /// A new job set up already, as a script asks for it.
    NewJobWith(Job),
    Open,
    /// Open a recently used project by its path.
    OpenRecent(PathBuf),
    Example,
    /// Restore unsaved work a program left behind (#94).
    Restore(crate::recovery::Left),
}

struct PpDialog {
    editing: gcode::PostProcessor,
    index: Option<usize>,
    hook_tab: usize,
}

/// The material manager: a working copy of the whole list, applied when it is saved.
struct MaterialDialog {
    list: Vec<Material>,
    /// The material shown in the editor.
    index: usize,
    /// Materials added here, each with the material whose tools it starts from.
    added: Vec<(String, String)>,
    /// Materials deleted here (their tools go with them).
    removed: Vec<String>,
}

struct ToolDialog {
    editing: Tool,
    /// The tool values when the dialog opened, for change-highlight in the list.
    original: Vec<crate::tools::ToolEntry>,
    material: String,
    /// Index into `entries`; `None` = creating a new tool.
    index: Option<usize>,
    /// Working copy of the library; propagated to lib only on save.
    entries: Vec<crate::tools::ToolEntry>,
}

/// A new shape being drawn by dragging. Selecting, moving, resizing and node editing are
/// gestures of the shape editor (`shape_edit::Editor`).
struct Drawing {
    start: Pt,
    end: Pt,
}

/// Arrow keys move the selection (or the picked node) by this much; with Shift by the larger step.
const NUDGE_STEP: f64 = 1.0; // estimated
const NUDGE_STEP_BIG: f64 = 10.0; // estimated

/// How far an arrow key moves the selection with `modifiers` held: ten times as far with ⇧ alone.
fn nudge_step(modifiers: egui::Modifiers) -> f64 {
    if modifiers.shift && !modifiers.command {
        NUDGE_STEP_BIG
    } else {
        NUDGE_STEP
    }
}

#[cfg(test)]
mod nudge_tests {
    use super::*;

    #[test]
    fn an_arrow_key_moves_one_step_and_ten_with_shift_as_the_shortcut_list_says() {
        assert_eq!(nudge_step(egui::Modifiers::NONE), NUDGE_STEP);
        assert_eq!(nudge_step(egui::Modifiers::SHIFT), NUDGE_STEP_BIG);
        assert_eq!(nudge_step(egui::Modifiers::SHIFT | egui::Modifiers::COMMAND), NUDGE_STEP, "⌘⇧ is no step of its own");
        let rows: Vec<String> = shortcuts::WITH_MOUSE.iter().map(|(k, _)| k.to_string()).collect();
        assert!(!rows.iter().any(|k| k.contains("⌘⇧")), "{rows:?}");
    }
}
/// Snap radius in whole screen pixels.
const SNAP_RADIUS_PX: f64 = 10.0; // estimated
/// The snap-radius slider's limits; the radius is kept between them.
const SNAP_RADIUS_MIN_PX: f64 = 2.0; // estimated
const SNAP_RADIUS_MAX_PX: f64 = 30.0; // estimated
/// Grid spacing for grid snapping, in mm.
/// The grid is hidden and grid snapping is off by default.
const GRID_SPACING: f64 = 5.0;
/// The snapping grid of an inch document, in mm: an eighth of an inch.
const INCH_GRID_SPACING: f64 = 25.4 / 8.0;
/// Angle step for turning the selection with Shift held; steps from 0° to 90° are accepted
/// (see `shape_edit::snap::MAX_ANGLE_STEP`).
const ANGLE_STEP: f64 = 15.0;
/// Angle step for drawing a line/polyline with Shift held: 45° (0/45/90/…), the common pattern in
/// PowerPoint, Keynote, Sketch, Affinity and Figma, where Shift constrains a drawn line to 45°
/// increments. An angle step is always within 0°..90°.
const LINE_ANGLE_STEP: f64 = 45.0;
/// Every how many seconds unsaved work is kept aside (#94).
// WHY fixed and not a setting: writing a copy in the background costs next to nothing, so there is
// nothing to weigh, and a minute loses little after a crash
const AUTOSAVE_SECS: f64 = 60.0;

/// The width (screen px) of a selected shape's solid outline (rings and open vectors). A picked or
/// hovered part of it is drawn at this same width, in another colour — it never gets thicker.
const SELECTED_OUTLINE_WIDTH: f32 = 2.0;
/// How much one press of + or - zooms.
const ZOOM_STEP: f32 = 1.25;

struct Editor {
    tp: Toolpath,
    index: Option<usize>,
    kind: &'static str,
    /// What is typed in the start and cut depth fields (a number, a formula or variables), and the
    /// behaviour they share with every number field (suggestions, cursor).
    depth_text: [String; 2],
    depth_input: input::ConstraintInput,
}

impl Editor {
    fn new(tp: Toolpath, index: Option<usize>, kind: &'static str) -> Self {
        let show = |expr: &Option<String>, value: f64| expr.clone().unwrap_or_else(|| shape_edit::units::num(value));
        let depth_text = [show(&tp.start_expr, tp.start_depth), show(&tp.cut_expr, tp.cut_depth)];
        Editor { tp, index, kind, depth_text, depth_input: input::ConstraintInput::default() }
    }
}

/// The slowest and the fastest the simulation runs, as a multiple of real time (the slider's
/// middle is exactly real time).
pub(crate) const SIM_RATE_MIN: f64 = 1.0 / 60.0;
pub(crate) const SIM_RATE_MAX: f64 = 60.0;

struct Sim {
    hm: HeightMap,
    /// (toolpath index, moves done) while the animation runs
    anim: Option<(usize, usize)>,
    /// Machine time (seconds) that has come due but was not yet spent on moves.
    budget: f64,
    /// How far into the move being cut the cutter is (0 to 1), and where it is.
    frac: f64,
    pos: Option<[f64; 3]>,
}

impl Sim {
    fn new(hm: HeightMap, anim: Option<(usize, usize)>) -> Sim {
        Sim { hm, anim, budget: 0.0, frac: 0.0, pos: None }
    }
}

use cnc_core::document::Document;
pub(crate) use cnc_core::pattern::Pattern;

/// The open pattern dialog: the settings being edited and which source they belong to. `group` is
/// `Some` when an existing pattern is being changed (double-click on its marker), `None` for a new
/// one being created from the current selection.
pub(super) struct PatternForm {
    pub source: Guid,
    pub group: Option<Guid>,
    pub cols: String,
    pub rows: String,
    pub dist_x: String,
    pub dist_y: String,
    /// Set for a circular pattern (count, angle, centre); the grid fields are then unused.
    pub circular: Option<cnc_core::pattern::Circular>,
    pub error: Option<String>,
}

/// Inline editing of a fillet radius in the drawing.
pub(super) struct CornerEdit {
    pub id: Guid,
    pub path: usize,
    pub node: usize,
    pub text: String,
    pub rect: Rect,
    /// The fixed screen anchor the field opened at (the corner's label centre). Used as a stable
    /// fallback so the field never creeps when the live label can't be found for a frame.
    pub at: egui::Pos2,
    pub error: Option<String>,
    /// Suggestions and cursor of the shared number field.
    pub(in crate::app) input: input::ConstraintInput,
}

pub struct App {
    /// What is drawn and milled, without the window (see [`Document`]).
    doc: Document,
    /// The plugin [`DrawTool::Plugin`] places, by its key; and its fields in the properties panel.
    plugin_tool: String,
    plugin_fields: Option<plugins::PluginFields>,
    plugin_window: plugin_window::PluginWindow,
    /// The outlines chosen of plugin shapes (see `outlines`).
    parts: Vec<cnc_core::toolpath::Part>,
    editor: Option<Editor>,
    /// The recalculation service: toolpath moves and 2D bands, worked out on one background thread
    /// whenever the document changes (see `recalc`).
    recalc: recalc::Recalc,
    lib: ToolLibrary,
    materials: MaterialLibrary,
    tool: DrawTool,
    drawing: Option<Drawing>,
    /// Selection plus move / resize / node gestures.
    edit: ShapeEditor<Item>,
    /// Whether the gesture in progress saved an undo step (dropped again if nothing changed).
    gesture_undo: bool,
    /// The document before a field began to be dragged or typed in (properties panel, travel
    /// heights, variables): the whole edit becomes one undo step once the mouse is let go and no
    /// field has the keyboard any more, or as soon as any other step is recorded.
    field_before: Option<Document>,
    poly: Vec<Pt>,
    zoom: f32,
    origin: Pos2,
    fitted: bool,
    mode: ViewMode,
    cam: Camera,
    sim: Option<Sim>,
    /// How fast the simulation runs: 1 is real time (the machine's own pace), the slider's
    /// middle; from a sixtieth of it to sixty times.
    sim_rate: f64,
    /// Simulation quality in grid points per mm.
    sim_quality: f64,
    start_page: bool,
    /// Which page of the start-page carousel is showing (0 = welcome, 1 = PatternMaster, 2 = HoruCNC).
    start_page_idx: usize,
    job_dialog: Option<(Job, bool)>,
    /// The job the person set up last (size, units, zero point, material): a new job starts from
    /// it. Remembered between runs.
    last_job: Option<Job>,
    postprocs: Vec<gcode::PostProcessor>,
    /// The folder the post-processors are kept in, one file each; none in the self-test.
    postproc_dir: Option<std::path::PathBuf>,
    post_idx: usize,
    pp_dialog: Option<PpDialog>,
    tool_dialog: Option<ToolDialog>,
    material_dialog: Option<MaterialDialog>,
    /// The undo steps; whoever wants to hear of a change listens to it.
    history: cnc_core::history::History,
    path: Option<PathBuf>,
    recent_files: Vec<PathBuf>,
    thumb_pending: u8,
    /// When the thumbnail was started (seconds), so a screenshot that never comes does not hold the program.
    thumb_started: f64,
    /// What the save-changes question had chosen (closing, a new job, ...): it waits until the
    /// thumbnail of the saved file is taken, since the window or the document would be gone by then.
    after_thumb: Option<Pending>,
    thumb_restore_mode: Option<ViewMode>,
    /// The "Show G-code motion" switch to put back after the thumbnail (taken off for it).
    thumb_restore_bands: bool,
    /// The moves of the G-code shown over the 3D view (see `gcode_overlay`).
    gcode_overlay: Option<gcode_overlay::GcodeOverlay>,
    /// The selection the toolpath list last scrolled for (it scrolls to the toolpaths of a new selection).
    tp_scrolled_for: Vec<Guid>,
    /// The device that scrolled last was a mouse wheel (it zooms), not a trackpad (it pans, #79).
    scroll_by_wheel: bool,
    /// A left drag begun with Space held, moving the view (#112).
    space_drag: bool,
    /// Space, held now, moved the view: letting it go ends no line.
    space_panned: bool,
    /// The file of an import that could not be found when it was to be read again (shows a notice).
    import_missing: Option<String>,
    /// A DXF file waiting for its unit or its layers to be chosen (the window that asks, #66, #68).
    dxf_ask: Option<dialogs::DxfAsk>,
    /// The plugins a project just opened needs but that are not there, and how many of its shapes
    /// could not be freed from them (shows a notice).
    plugins_missing: Option<dialogs::PluginsMissing>,
    /// A project that could not be opened, and why (the window that says so).
    open_failed: Option<project_io::OpenFailure>,
    /// Why the clipboard could not be pasted here, for the window that says so (#40).
    paste_refused: Option<String>,
    mouse_mm: Option<Pt>,
    /// How close two loose ends must be (mm) for the Join operation to weld them to one point.
    join_dist: f64,
    /// The open pattern dialog (create or edit), if any.
    pattern_form: Option<PatternForm>,
    /// The circular pattern tool's shape, once clicked: the next click picks the centre.
    circ_source: Option<Guid>,
    /// The circular pattern whose centre marker is being dragged (its group).
    circ_center_drag: Option<Guid>,
    /// Where each circular pattern's centre marker is on the screen (group, place).
    circ_center_marks: Vec<(Guid, Pos2)>,
    /// The virtual cursor and action queue for screen demos (see `demo`).
    demo: demo::Demo,
    /// Where the script engine hands its commands to the app (see [`control`]).
    control: control::Bus,
    /// Checks GitHub for a newer release (shown in the About window).
    update: update::Update,
    /// A pending screenshot: (path, frame counter, close the window afterwards). The command-line
    /// `--screenshot` mode closes when done; a script's screenshot of a running app must not.
    shot: Option<(PathBuf, u32, bool)>,
    /// A video recording of the window in progress (the `recording_start` command).
    recorder: Option<crate::recording::Recorder>,
    /// The platform format the window was last set to (`window format=…`); a recording started
    /// afterwards comes out at that format's size. A plain width/height clears it.
    video_format: Option<&'static crate::recording::VideoFormat>,
    /// Why the running recording broke off, kept for the `recording_stop` that ends it.
    recording_failed: Option<String>,
    /// What the running recording captures: the window, or the whole screen.
    recording_area: crate::recording::RecordingArea,
    /// While a whole-screen recording runs, the desktop icons are hidden; this guard brings them back
    /// when the recording stops (or the app drops).
    desktop_icons: Option<crate::recording::screen::DesktopIcons>,
    about: bool,
    /// The "Check for updates" status dialog (GridCraft-style): shown while and after a check.
    update_dialog: bool,
    /// Whether the app looks for a newer release by itself at start-up (the switch in the update
    /// dialog; on unless turned off there).
    update_on_start: bool,
    /// The document as last saved, opened or created (as project text): what the changes are measured against.
    saved_text: String,
    /// "Don't save" was chosen: closing may go on.
    discard: bool,
    /// Changes would be lost by this: the question is open.
    unsaved: Option<Pending>,
    /// Whether there are unsaved changes, looked at a few times a second for the title bar.
    dirty_shown: bool,
    dirty_checked: f64,
    /// The history's word of every change, to look at once whether there are unsaved changes.
    dirty_news: std::sync::mpsc::Receiver<cnc_core::history::Change>,
    /// Take the saved text again after the next frame: the first frame may settle values (variables, constraints).
    rebase: bool,
    /// The folder where unsaved work is kept aside (#94); none in the screenshot and self-test runs.
    recovery: Option<crate::recovery::Store>,
    /// This program's copy of the unsaved work, written in the background.
    keeper: Option<crate::recovery::Keeper>,
    /// Copies left by a program that ended without being asked, offered back at the start.
    left_behind: Vec<crate::recovery::Left>,
    /// When the copy was last looked at (seconds of the app's clock).
    autosave_checked: f64,
    /// The project text last kept aside, so an unchanged drawing is not written again.
    autosaved: Option<String>,
    /// The export is asking how to save toolpaths that need more than one tool: their positions.
    /// With several tools: one file per tool (a ZIP) instead of everything in one file.
    export_per_tool: bool,
    /// The window for exporting the toolpaths (which ones, which post-processor) is open.
    export_dialog: bool,
    /// The window for exporting the drawing to another program's file is open, with the chosen
    /// format, its settings and which shapes.
    export_file: bool,
    export_format: usize,
    export_settings: crate::export::Settings,
    export_scope: dialogs::ExportScope,
    tools_open: bool,
    /// Snapping switches and what a drawing tool's pointer snapped to. The three move-snap policies
    /// are switched on their own or together: geometry (bounding box), centre, gap (equal spacing).
    snap_to_geometry: bool,
    snap_to_center: bool,
    snap_to_gap: bool,
    snap_grid: bool,
    /// Whether the grid lines are drawn (a decoration only; snapping to them is `snap_grid`).
    show_grid: bool,
    grid_spacing: f64,
    snap_mark: Option<(Pt, SnapKind)>,
    /// Snap radius in whole pixels, kept between the slider's limits.
    snap_radius_px: f64,
    /// Dimension fields of a freshly drawn shape, and the text of the angle field.
    dims: Option<fields::DimEdit>,
    angle_text: String,
    /// Set by `--selftest`: synthetic mouse gestures and checks.
    selftest: Option<selftest::SelfTest>,
    /// The file window that is open, if one is (see `file_ask`).
    file_ask: Option<file_ask::FileAsk>,
    /// The rectangle the self-test's variable stages work on.
    selftest_pair: Option<(Guid, Guid)>,
    selftest_offset_source: Option<Guid>,
    selftest_rect: Option<Guid>,
    /// GPU renderer for the 3D preview.
    gl3d: crate::view3d::Renderer,
    /// Draw the toolpath lines over the 3D preview.
    paths_in_3d: bool,
    /// The toolpath clicked in the list (what "selected" means for preview and export).
    tp_selected: Option<usize>,
    /// The toolpath whose row the pointer is over: the 3D view shows the outlines it cuts.
    tp_hovered: Option<usize>,
    /// What is wrong in the document now, worked out every frame (see [`cnc_core::issues`]).
    issues: Vec<cnc_core::issues::Issue>,
    /// The window with all of them is open.
    issues_open: bool,
    /// The part whose badge opened that window: its entries are marked there, and scrolled to
    /// once (`true` until then).
    issues_focus: Option<(cnc_core::issues::Subject, bool)>,
    /// The entry the pointer is over in that window: what it is about is lit up in the drawing.
    issue_hovered: Option<usize>,
    preview_scope: PreviewScope,
    output_scope: OutputScope,
    /// What was copied with ⌘C: shapes, their own constraints and the toolpaths that cut them.
    clipboard: Clip,
    /// The form of the tool chosen in the tool column, beside it.
    tool_form: Option<ToolForm>,
    /// What the vector operations remember between clicks (see `vector_ops`).
    vops: vector_ops::VectorOps,
    /// Folded tool column: the tool last picked in each group, and the group whose tools are
    /// open beside it (with where).
    tool_choice: [usize; layout::GROUP_COUNT],
    /// The toolpath being dragged to a new place in the list (its index), and where each row's grip
    /// was drawn last frame (for the self-test).
    tp_drag: Option<usize>,
    tp_grips: Vec<Rect>,
    /// The layer being dragged to a new position in the layer list (its index).
    layer_drag: Option<usize>,
    opacity_before_drag: Option<f32>,
    flyout: Option<(usize, Pos2)>,
    /// Whether the variables dialog is open; `vars_dirty` triggers working the variables out again.
    vars_open: bool,
    vars_dirty: bool,
    /// What happened to variables since the last frame (added, deleted, renamed), waiting for
    /// everything that depends on them to react; and what the last frame's reaction handled.
    var_events: Vec<shape_edit::VarEvent>,
    var_log: Vec<shape_edit::VarEvent>,
    /// The names the rest of the document uses for each variable (same order as `vars`): a
    /// name typed in the dialog only counts once it is valid, then users are renamed.
    vars_committed: Vec<String>,
    /// A name being typed in the variables dialog, by the name the variable has (#46): it is taken
    /// over when its field is left, if it is valid and free; otherwise it stays, with the reason
    /// under the field, and the variable keeps its name.
    var_name_drafts: std::collections::HashMap<String, String>,
    /// A variable just added: its name field takes the cursor (with the name selected).
    new_var: Option<variables::NewVariable>,
    /// The decorations of the 3D view (the view cube).
    view_decos: crate::decorations::view3d::ViewDecorations,
    /// Show the dimension lines of the selection and of constrained shapes ("Maße anzeigen").
    show_dims: bool,
    /// The dimension mode (D), the value being typed, where the dimension values were drawn last
    /// frame, and whether toolpaths wait for a drag to end.
    dim_mode: Option<distance::DimMode>,
    /// The mode that makes level/upright lines (H) and where their symbols were drawn last frame.
    align_mode: Option<align::AlignMode>,
    align_labels: Vec<(usize, Rect)>,
    /// The mode that makes point-on-line (Coincident) constraints, and where their symbols were
    /// drawn last frame (for choosing and deleting them).
    on_line_mode: Option<on_line::OnLineMode>,
    on_line_labels: Vec<(usize, Rect)>,
    /// The fix mode (pin points where they are), and the pins drawn last frame.
    fix_mode: Option<fix::FixMode>,
    fix_labels: Vec<(usize, Rect)>,
    /// The mode that makes tangent constraints (a line touching a circle/arc), and where their
    /// symbols were drawn last frame.
    tangent_mode: Option<tangent::TangentMode>,
    tangent_labels: Vec<(usize, Rect)>,
    /// The text whose outline is being picked right now ("Envelope", see `constraints/text_fit.rs`),
    /// and the last poured letters per relation (so a fit is only worked out again when the text or
    /// its outline changed).
    text_fit_pick: Option<Guid>,
    /// While the O tool is placing an offset: the source picked, and the value being typed (+/−
    /// millimetres, like a dimension). No property panel — just this field.
    offset_edit: Option<offset::OffsetEdit>,
    /// Where each offset's value label was drawn last frame (index into `offsets`, its rect).
    offset_labels: Vec<(usize, Rect)>,
    /// The font field of a text's properties: its search words and the font previews drawn so far.
    font_picker: crate::widgets::FontPicker,
    /// Where each Envelope symbol was drawn last frame (index into `text_fits`, its rect).
    text_fit_labels: Vec<(usize, Rect)>,
    /// The guide grabbed on the ruler right now (its id), and the offset where the drag began.
    guide_drag: Option<(crate::guides::GuideId, f64)>,
    /// The guide selected on the ruler (deletable with Delete), if any.
    guide_selected: Option<crate::guides::GuideId>,
    /// Editing a guide's distance (its id, the text, the label rect). Opened by a long press on
    /// the number, like the distance constraints.
    guide_edit: Option<guides::GuideEdit>,
    /// Tab was pressed while the guide's number field was open (taken out of the input, it takes
    /// a suggestion there, as in the distance field).
    guide_tab: bool,
    /// A Tab press taken for the open fillet-radius field.
    corner_tab: bool,
    /// A long press on a guide number in progress: the guide id and when it began.
    guide_press: Option<(crate::guides::GuideId, f64)>,
    /// Where each guide's number label was drawn last frame (for the long press).
    guide_labels: Vec<(crate::guides::GuideId, Rect)>,
    /// The visible-menu driver for the menu commands of a script: the screen rect of each top-level menu button
    /// (by menu name) and each menu item (by command id), recorded while they are drawn, plus the
    /// command being driven through the menu right now. Lets a script's menu command open the real
    /// menu with the cursor and click the item, so a recording shows what a person would do.
    menu_button_rects: std::collections::HashMap<String, Rect>,
    menu_item_rects: std::collections::HashMap<&'static str, Rect>,
    /// Where the controls the agent commands click were drawn last frame, by name: the panels' fold
    /// buttons ("panel.tools", "panel.milling") and the 2D/3D toggle ("view.toggle"). The commands
    /// move the visible mouse there and really click, like a person.
    control_rects: std::collections::HashMap<&'static str, Rect>,
    menu_drive: Option<menu_drive::MenuDrive>,
    /// Interleaves visible-cursor gestures with the changes they stand for, so an agent command only
    /// happens once the mouse has arrived (see `agent_script.rs`).
    agent_script: agent_script::AgentScript,
    /// Frames the virtual cursor has been idle (nothing playing): it hides itself after a short rest.
    cursor_idle: u32,
    /// The changing subtitle caption (the `text_subtitle` command), if one is showing.
    text_overlay: Option<text_overlay::TextOverlay>,
    /// The standing title caption (the `title_overlay` command), if one is showing.
    title_overlay: Option<text_overlay::TextOverlay>,
    distance_edit: Option<distance::DistanceEdit>,
    distance_labels: Vec<(usize, Rect)>,
    /// The dimension lines of the distances shown without their value (the faint view): they can
    /// be grabbed on the line itself.
    distance_lines: Vec<(usize, [Pos2; 2])>,
    /// Where the problem badges on the canvas are: a press there is the badge's, not the label's.
    canvas_badges: Vec<Rect>,
    /// Which tool cursor is drawn over the drawing this frame (for the self-test).
    custom_cursor_badge: Option<cursor::Badge>,
    /// Tab was pressed while a distance value field was open (it suggests, it doesn't type).
    distance_tab: bool,
    /// The constraint chosen by a click on its value (Entf deletes it).
    selected_constraint: Option<distance::LabelTarget>,
    label_press: Option<distance::LabelPress>,
    /// Where the shown dimension values were drawn last frame (shape, which size, place): a
    /// click on one opens it for editing.
    dim_labels: Vec<(Guid, shape_edit::Dim, Rect)>,
    /// The dimension lines of sizes shown without their value (the faint view), to grab them.
    dim_lines: Vec<(Guid, shape_edit::Dim, [Pos2; 2])>,
    /// Fillet radius labels drawn in the canvas: (shape_id, path_index, node_index, screen rect).
    corner_labels: Vec<(Guid, usize, usize, Rect)>,
    /// Pattern source markers drawn in the canvas: (source_id, screen rect) for hover and double-click.
    pattern_markers: Vec<(Guid, Rect)>,
    /// The fillet radius being edited inline: (shape_id, path_index, node_index, text, rect, error).
    corner_edit: Option<CornerEdit>,
    /// The job's size (X, Y, Z) the variables were last worked out for.
    vars_job: [f64; 3],
    /// The layer the toolpath editor window was drawn on last frame (for the self-test).
    editor_layer: Option<egui::LayerId>,
    /// Stored at the start of every frame so background work can wake the UI.
    egui_ctx: Option<egui::Context>,
    /// The open tab under the toolpath list, and whether that panel is unfolded.
    paths_open: bool,
    /// Where the drawing (or the 3D view) was laid out last frame.
    canvas_rect: Rect,
    /// A press that confirmed typed sizes is ignored by the drawing until it is let go.
    swallow_press: bool,
    /// What is drawn around and under the design (board, grid, rulers, axis cross…).
    sheet: sheet::Decorations,
    /// The "Tastenkürzel" window.
    shortcuts_open: bool,
    /// The script window (a second window): its open flag, the script text, and the player.
    script_open: bool,
    /// Whether the script window was open last frame, so the sample is offered only on a fresh open.
    script_was_open: bool,
    script_text: String,
    script: script::Script,
    /// The presenter's aids while a script plays: the teleprompter text and a wait for their input.
    presenter: presenter::Presenter,
    /// The script editor's autocomplete state.
    script_editor: crate::scripting::editor::EditorState,
    /// The command help window (every command, its parameters and what they mean) and its search.
    command_help_open: bool,
    command_help_filter: String,
    /// When the agent guide was last copied (egui time), for the short "copied" note on its button.
    agent_md_copied: Option<f64>,
    /// The small window for a new layer, a new name or a layer being deleted.
    layer_dialog: Option<layers_ui::LayerDialog>,
    /// Review only: keep the layer list open.
    layer_open: bool,
    /// The last chosen layer type in the "new layer" dialog (persisted across restarts).
    last_layer_image: bool,
    /// Decoded image textures keyed by layer id; rebuilt when the image bytes change.
    image_textures: HashMap<u32, (egui::TextureHandle, [u32; 2])>,
    /// The calibrate-image mode: pick two points, enter distance.
    calibrate_mode: Option<image_tools::CalibrateMode>,
    /// The scan dialog ("Werkzeug scannen"), while it is open: its camera runs as long.
    scan: Option<crate::scan::ScanWindow>,
    /// The camera the scan window starts with, for each set of cameras ([`crate::scan::CameraChoices`]).
    camera_choices: crate::scan::CameraChoices,
    /// The dark colours are in use right now.
    dark: bool,
    /// What the person chose: follow the system, light or dark.
    theme_choice: crate::theme::Choice,
    lang: crate::lang::Lang,
    /// The user picked the language: it is remembered. Until then the system's is taken at every
    /// start.
    lang_chosen: bool,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, shot: Option<PathBuf>, selftest: bool) -> Self {
        // the theme is remembered between runs; the review runs (screenshot, self-test) use CNCCRAFT_DARK
        let theme_choice = if shot.is_some() || selftest {
            if std::env::var("CNCCRAFT_DARK").is_ok() { crate::theme::Choice::Dark } else { crate::theme::Choice::Light }
        } else {
            cc.storage.and_then(|s| s.get_string("cnccraft_theme").or_else(|| s.get_string("funke_theme"))).map_or(crate::theme::Choice::System, |v| crate::theme::Choice::from_key(&v))
        };
        // the review runs read German unless CNCCRAFT_LANG says otherwise; else the remembered
        // language, else the system's
        let (lang, lang_chosen) = if shot.is_some() || selftest {
            (std::env::var("CNCCRAFT_LANG").ok().and_then(|c| crate::lang::Lang::from_code(&c)).unwrap_or(crate::lang::Lang::De), false)
        } else {
            match cc.storage.and_then(|s| s.get_string("cnccraft_lang")).and_then(|c| crate::lang::Lang::from_code(&c)) {
                Some(l) => (l, true),
                None => (crate::lang::Lang::system(), false),
            }
        };
        lang.apply();
        if shot.is_none() && !selftest {
            crate::quit::install(&cc.egui_ctx);
        }
        let dark = theme_choice.dark(cc.egui_ctx.system_theme());
        crate::theme::install_fonts(&cc.egui_ctx);
        crate::theme::apply(&cc.egui_ctx, dark);
        // a desktop CNC program has no "press and hold for a context menu": on a touchscreen egui
        // treats a held press as a long-touch and paints a filling progress bar on the field under
        // the finger (and keeps repainting for it). Turn that off so the number fields just edit.
        cc.egui_ctx.options_mut(|o| o.input_options.max_click_duration = f64::INFINITY);
        let mut app = App {
            doc: Document::default(),
            // the reviews and the self-test see only what comes along
            plugin_window: plugin_window::PluginWindow::new(if shot.is_none() && !selftest { eframe::storage_dir("CncCraft").map(|d| d.join("plugins")) } else { None }),
            plugin_tool: String::new(),
            plugin_fields: None,
            parts: vec![],
            editor: None,
            recalc: recalc::Recalc::default(),
            lib: cc.storage.and_then(|s| s.get_string("cnccraft_tools")).map_or_else(ToolLibrary::load, |json| ToolLibrary::load_from(&json)),
            materials: cc.storage.and_then(|s| s.get_string("cnccraft_materials")).map_or_else(MaterialLibrary::load, |json| MaterialLibrary::load_from(&json)),
            tool: DrawTool::Select,
            drawing: None,
            edit: ShapeEditor::default(),
            gesture_undo: false,
            field_before: None,
            poly: vec![],
            zoom: 2.0,
            origin: Pos2::ZERO,
            fitted: false,
            mode: ViewMode::TwoD,
            cam: Camera::default(),
            sim: None,
            sim_rate: cc.storage.and_then(|s| s.get_string("cnccraft_sim_rate")).and_then(|v| v.parse::<f64>().ok()).map_or(1.0, |v| v.clamp(SIM_RATE_MIN, SIM_RATE_MAX)),
            sim_quality: cc.storage.and_then(|s| s.get_string("cnccraft_sim_quality")).and_then(|v| v.parse().ok()).unwrap_or(sim::SIMULATION_QUALITY),
            start_page: true,
            start_page_idx: 0,
            job_dialog: None,
            last_job: cc.storage.and_then(|s| s.get_string("cnccraft_last_job")).and_then(|json| serde_json::from_str(&json).ok()),
            postprocs: gcode::builtins_sorted(),
            postproc_dir: if shot.is_none() && !selftest { eframe::storage_dir("CncCraft").map(|d| d.join("postprocessors")) } else { None },
            post_idx: cc.storage.and_then(|s| s.get_string("cnccraft_post_idx")).and_then(|v| v.parse::<usize>().ok()).unwrap_or(0),
            pp_dialog: None,
            tool_dialog: None,
            material_dialog: None,
            history: cnc_core::history::History::new(100),
            path: None,
            recent_files: cc.storage
                .and_then(|s| s.get_string("cnccraft_recent"))
                .and_then(|s| serde_json::from_str::<Vec<String>>(&s).ok())
                .map(|v| v.into_iter().map(PathBuf::from).collect())
                .unwrap_or_default(),
            thumb_pending: 0,
            thumb_started: 0.0,
            after_thumb: None,
            thumb_restore_mode: None,
            thumb_restore_bands: false,
            gcode_overlay: None,
            tp_scrolled_for: Vec::new(),
            scroll_by_wheel: true,
            space_drag: false,
            space_panned: false,
            import_missing: None,
            dxf_ask: None,
            plugins_missing: None,
            open_failed: None,
            paste_refused: None,
            mouse_mm: None,
            join_dist: 0.5,
            pattern_form: None,
            circ_source: None,
            circ_center_drag: None,
            circ_center_marks: vec![],
            demo: demo::Demo::default(),
            control: control::Bus::new(),
            update: update::Update::default(),
            shot: shot.map(|p| (p, 0, true)),
            recorder: None,
            video_format: None,
            recording_failed: None,
            recording_area: crate::recording::RecordingArea::default(),
            desktop_icons: None,
            about: false,
            update_dialog: false,
            update_on_start: cc.storage.and_then(|s| s.get_string("cnccraft_update_on_start")).is_none_or(|v| v != "false"),
            saved_text: String::new(),
            discard: false,
            unsaved: None,
            dirty_shown: false,
            dirty_checked: 0.0,
            dirty_news: std::sync::mpsc::channel().1,
            rebase: false,
            recovery: None,
            keeper: None,
            left_behind: Vec::new(),
            autosave_checked: 0.0,
            autosaved: None,
            export_per_tool: cc.storage.and_then(|s| s.get_string("cnccraft_export_per_tool")).is_some_and(|v| v == "true"),
            export_dialog: false,
            export_file: false,
            export_format: 0,
            export_settings: crate::export::Settings::default(),
            export_scope: dialogs::ExportScope::All,
            tools_open: cc.storage.and_then(|s| s.get_string("cnccraft_tools_open")).is_none_or(|v| v != "false"),
            snap_to_geometry: cc.storage.and_then(|s| s.get_string("cnccraft_snap_to_geometry")).is_none_or(|v| v != "false"),
            snap_to_center: cc.storage.and_then(|s| s.get_string("cnccraft_snap_to_center")).is_none_or(|v| v != "false"),
            snap_to_gap: cc.storage.and_then(|s| s.get_string("cnccraft_snap_to_gap")).is_none_or(|v| v != "false"),
            // WHY: new keys, not the old "cnccraft_snap_grid" that did both: both start off once
            snap_grid: cc.storage.and_then(|s| s.get_string("cnccraft_grid_snap")).is_some_and(|v| v == "true"),
            show_grid: cc.storage.and_then(|s| s.get_string("cnccraft_grid_shown")).is_some_and(|v| v == "true"),
            grid_spacing: cc.storage.and_then(|s| s.get_string("cnccraft_grid_spacing")).and_then(|v| v.parse().ok()).unwrap_or(GRID_SPACING),
            snap_mark: None,
            snap_radius_px: cc.storage.and_then(|s| s.get_string("cnccraft_snap_radius")).and_then(|v| v.parse().ok()).unwrap_or(SNAP_RADIUS_PX),
            dims: None,
            angle_text: "0".into(),
            selftest: selftest.then(selftest::SelfTest::new),
            file_ask: None,
            selftest_pair: None,
            selftest_offset_source: None,
            selftest_rect: None,
            gl3d: Default::default(),
            paths_in_3d: cc.storage.and_then(|s| s.get_string("cnccraft_gcode_in_3d")).is_some_and(|v| v == "true"),
            clipboard: Clip::default(),
            tool_form: None,
            vops: vector_ops::VectorOps::new(),
            tool_choice: [0; layout::GROUP_COUNT],
            tp_drag: None,
            layer_drag: None,
            opacity_before_drag: None,
            tp_selected: None,
            tp_hovered: None,
            issues: Vec::new(),
            issues_open: false,
            issues_focus: None,
            issue_hovered: None,
            preview_scope: cc.storage.and_then(|s| s.get_string("cnccraft_preview_scope")).map_or(PreviewScope::Visible, |v| match v.as_str() {
                "All" => PreviewScope::All,
                _ => PreviewScope::Visible,
            }),
            output_scope: cc.storage.and_then(|s| s.get_string("cnccraft_output_scope")).map_or(OutputScope::Visible, |v| match v.as_str() {
                "All" => OutputScope::All,
                _ => OutputScope::Visible,
            }),
            tp_grips: Vec::new(),
            flyout: None,
            vars_open: false,
            vars_dirty: true,
            var_events: Vec::new(),
            var_log: Vec::new(),
            vars_committed: Vec::new(),
            var_name_drafts: Default::default(),
            new_var: None,
            view_decos: crate::decorations::view3d::ViewDecorations::default(),
            show_dims: cc.storage.and_then(|s| s.get_string("cnccraft_show_dims")).is_some_and(|v| v == "true"),
            dim_mode: None,
            align_mode: None,
            align_labels: Vec::new(),
            on_line_mode: None,
            on_line_labels: Vec::new(),
            fix_mode: None,
            fix_labels: Vec::new(),
            text_fit_pick: None,
            offset_edit: None,
            offset_labels: Vec::new(),
            font_picker: Default::default(),
            text_fit_labels: Vec::new(),
            tangent_mode: None,
            tangent_labels: Vec::new(),
            guide_drag: None,
            guide_selected: None,
            guide_edit: None,
            guide_tab: false,
            corner_tab: false,
            guide_press: None,
            guide_labels: Vec::new(),
            menu_button_rects: std::collections::HashMap::new(),
            menu_item_rects: std::collections::HashMap::new(),
            control_rects: std::collections::HashMap::new(),
            menu_drive: None,
            agent_script: agent_script::AgentScript::default(),
            cursor_idle: 0,
            text_overlay: None,
            title_overlay: None,
            distance_edit: None,
            distance_labels: Vec::new(),
            distance_lines: Vec::new(),
            canvas_badges: Vec::new(),
            custom_cursor_badge: None,
            distance_tab: false,
            selected_constraint: None,
            label_press: None,
            dim_labels: Vec::new(),
            dim_lines: Vec::new(),
            corner_labels: Vec::new(),
            pattern_markers: Vec::new(),
            corner_edit: None,
            vars_job: [0.0; 3],
            editor_layer: None,
            egui_ctx: None,
            paths_open: cc.storage.and_then(|s| s.get_string("cnccraft_paths_open")).is_none_or(|v| v != "false"),
            canvas_rect: Rect::NOTHING,
            swallow_press: false,
            sheet: sheet::Decorations::default(),
            shortcuts_open: false,
            script_open: false,
            script_was_open: false,
            // the saved script survives a restart; empty when there is none yet (the sample is
            // offered when the window first opens)
            script_text: cc.storage.and_then(|s| s.get_string("cnccraft_script")).unwrap_or_default(),
            script: script::Script::default(),
            presenter: Default::default(),
            script_editor: crate::scripting::editor::EditorState::default(),
            command_help_open: false,
            command_help_filter: String::new(),
            agent_md_copied: None,
            dark,
            theme_choice,
            lang,
            lang_chosen,
            layer_dialog: None,
            layer_open: false,
            last_layer_image: cc.storage.and_then(|s| s.get_string("cnccraft_layer_type")).is_some_and(|v| v == "image"),
            image_textures: HashMap::new(),
            calibrate_mode: None,
            scan: None,
            camera_choices: cc.storage.and_then(|s| s.get_string("cnccraft_scan_cameras")).map(|j| crate::scan::CameraChoices::from_json(&j)).unwrap_or_default(),
        };
        app.doc.derived.plugins = std::sync::Arc::new(app.plugin_window.plugins());
        // the toolpaths are worked out again whenever the history tells of a change
        app.recalc.listen(app.history.subscribe());
        app.dirty_news = app.history.subscribe();
        // shipped materials the tool library has no tools for start from the hardwood tools, held
        // within their own limits
        for m in app.materials.list.iter().filter(|m| m.builtin) {
            app.lib.add_material("Hardwood", m);
        }
        app.read_postprocs();
        app.post_idx = app.post_idx.min(app.postprocs.len().saturating_sub(1));
        if cc.storage.and_then(|s| s.get_string("cnccraft_cam_perspective")).is_some_and(|v| v == "true") {
            app.cam.perspective = true;
        }
        if app.shot.is_some() || app.selftest.is_some() {
            app.load_example();
            // a review run on a given project instead of the example (CNCCRAFT_OPEN=file.cnccraft),
            // to measure or look at a real document
            if let Ok(path) = std::env::var("CNCCRAFT_OPEN") {
                app.open_path(PathBuf::from(path));
            }
            // the cutter-path overlay starts off for screenshots, so only the shot that asks for it
            // (CNCCRAFT_SHOW_GCODE, applied below) shows the bands and the others stay uncluttered
            app.paths_in_3d = false;
            // for the review screenshot: show the start page (with the sister-app cards) if asked
            if std::env::var("CNCCRAFT_SHOW_START").is_ok() {
                app.start_page = true;
            }
            // for the review screenshot: show the job dialog if asked, so its look is visible
            // the example cut from another material (its key), to review its look
            if let Ok(key) = std::env::var("CNCCRAFT_MATERIAL") {
                app.doc.job.material = key;
            }
            if std::env::var("CNCCRAFT_SHOW_DIALOG").is_ok() {
                app.job_dialog = Some((app.doc.job.clone(), true));
            }
            // the material manager on the job's material
            if std::env::var("CNCCRAFT_SHOW_MATERIALS").is_ok() {
                let key = app.doc.job.material.clone();
                app.open_material_dialog(&key);
            }
            // the variables dialog with a few variables (one broken), to review it
            if std::env::var("CNCCRAFT_SHOW_VARS").is_ok() {
                app.doc.vars.set("hoehe", "40");
                app.doc.vars.set("rand", "hoehe/4");
                app.doc.vars.set("breite", "platte_b - 2*rand");
                app.doc.vars.set("kaputt", "gibtsnicht + 1");
                app.vars_open = true;
            }
            // three layers, the text's switched off, the list open, to review it
            if std::env::var("CNCCRAFT_SHOW_LAYERS").is_ok() {
                let text = app.doc.shapes.iter().find(|s| matches!(s.shape, Shape::Text(_))).map(|s| s.id);
                let l2 = app.doc.layers.add("Beschriftung");
                let l3 = app.doc.layers.add("Bohrungen");
                app.doc.layers.set_locked(l3, true);
                app.doc.shapes.iter_mut().filter(|s| matches!(s.shape, Shape::Circle(_))).for_each(|s| s.layer = l3);
                app.doc.layers.activate(1);
                if let Some(t) = text {
                    app.doc.shapes.iter_mut().filter(|s| s.id == t).for_each(|s| s.layer = l2);
                }
                app.doc.layers.set_visible(l2, false);
                app.layer_open = true;
            }
            // a rectangle whose width is tied to a variable, with the dimensions switched on
            if std::env::var("CNCCRAFT_SHOW_CONSTRAINT").is_ok() {
                app.doc.vars.set("breite", "90");
                let id = app.add_shape(RectShape::new([100.0, 160.0], 10.0, 20.0));
                if let Some(it) = app.doc.shapes.iter_mut().find(|s| s.id == id) {
                    it.bound = vec![(shape_edit::Dim::Width, "breite".into())];
                }
                app.vars_dirty = true;
                app.edit.selection = vec![id];
                app.show_dims = true;
            }
            // the toolpath form with a depth formula, to review it
            if std::env::var("CNCCRAFT_SHOW_DEPTH").is_ok() {
                let mut tp = default_toolpath("cutout", &app.lib, &app.doc.job, vec![]);
                tp.cut_expr = Some("platte_d/2".into());
                tp.start_expr = Some("plat".into());
                app.editor = Some(Editor::new(tp, None, "cutout"));
                app.vars_dirty = true;
            }
            // the toolpath editor of a pocket, to review its operation icon in the header
            // the editor of one kind of toolpath (CNCCRAFT_SHOW_EDITOR=pocket, slot, profile …),
            // to review its form and its operation icon
            if let Ok(kind) = std::env::var("CNCCRAFT_SHOW_EDITOR") {
                let kind = ["profile", "cutout", "pocket", "slot", "drill", "vcarve"].into_iter().find(|k| *k == kind).unwrap_or("pocket");
                let tp = default_toolpath(kind, &app.lib, &app.doc.job, vec![]);
                app.editor = Some(Editor::new(tp, Some(0), kind));
                app.vars_dirty = true;
            }
            // the pattern dialog, opened on the example hexagon, to review it
            if std::env::var("CNCCRAFT_SHOW_ARRAY").is_ok() {
                if let Some(hex) = app.doc.shapes.iter().find(|s| matches!(s.shape, shape_edit::Shape::Polygon(_))).map(|s| s.id) {
                    app.edit.selection = vec![hex];
                    app.show_pattern_form(hex);
                }
            }
            // an applied pattern, to review the ghost children and the source marker
            if std::env::var("CNCCRAFT_SHOW_PATTERN").is_ok() {
                if let Some(hex) = app.doc.shapes.iter().find(|s| matches!(s.shape, shape_edit::Shape::Polygon(_))).map(|s| s.id) {
                    app.edit.selection = vec![hex];
                    let d = PatternForm { source: hex, group: None, cols: "3".into(), rows: "2".into(), dist_x: "40".into(), dist_y: "40".into(), circular: None, error: None };
                    app.apply_pattern_form(&d);
                }
            }
            // a line or a circle selected, to review their selection feedback
            if let Ok(what) = std::env::var("CNCCRAFT_SHOW_STYLE") {
                let id = if what == "circle" { app.add_shape(Circle::new([200.0, 150.0], 20.0)) } else { app.add_shape(shape_edit::Path::new(vec![[170.0, 140.0], [260.0, 165.0]], false)) };
                app.edit.selection = vec![id];
            }
            // a vector kept level, and a rectangle's side, to review the symbols
            if std::env::var("CNCCRAFT_SHOW_ALIGN").is_ok() {
                let id = app.add_shape(shape_edit::Path::new(vec![[200.0, 150.0], [270.0, 158.0], [270.0, 178.0]], false));
                app.doc.cons.aligns.push(shape_edit::Align { a: shape_edit::Anchor::Point(id, 5), b: shape_edit::Anchor::Point(id, 6), orient: shape_edit::Orient::Horizontal });
                app.doc.cons.aligns.push(shape_edit::Align { a: shape_edit::Anchor::Point(id, 6), b: shape_edit::Anchor::Point(id, 7), orient: shape_edit::Orient::Vertical });
                app.show_dims = true;
            }
            // the "Neue Variable" dialog, to review it
            if std::env::var("CNCCRAFT_SHOW_NEWVAR").is_ok() {
                app.doc.vars.set("breite", "300");
                app.open_new_variable();
                if let Some(nv) = &mut app.new_var {
                    nv.name = "hoehe".into();
                    nv.expr = "breite/6".into();
                    nv.input.select = None;
                }
            }
            // two rectangles with a horizontal distance and one from the plate's left edge
            if std::env::var("CNCCRAFT_SHOW_DISTANCE").is_ok() {
                // a rectangle with a set width: its top and bottom side show black
                let f = app.add_shape(RectShape::new([220.0, 150.0], 50.0, 30.0));
                app.doc.cons.distances.push(shape_edit::Distance { from: shape_edit::Anchor::Point(f, 0), to: shape_edit::Anchor::Point(f, 1), axis: shape_edit::Axis::Horizontal, expr: "50".into(), place: [220.0, 130.0], offset: None });
                let a = app.add_shape(RectShape::new([60.0, 70.0], 40.0, 30.0));
                let b = app.add_shape(RectShape::new([150.0, 90.0], 30.0, 30.0));
                app.doc.cons.distances.push(shape_edit::Distance { from: shape_edit::Anchor::Point(a, 1), to: shape_edit::Anchor::Point(b, 0), axis: shape_edit::Axis::Horizontal, expr: "breite/2".into(), place: [110.0, 140.0], offset: None });
                app.doc.cons.distances.push(shape_edit::Distance { from: shape_edit::Anchor::Edge(shape_edit::constraints::PLATE, 3), to: shape_edit::Anchor::Point(a, 0), axis: shape_edit::Axis::Aligned, expr: "25".into(), place: [20.0, 40.0], offset: None });
                app.doc.vars.set("breite", "30");
                app.vars_dirty = true;
                app.show_dims = true;
                app.dim_mode = Some(distance::DimMode::new(app.tool));
            }
            // the folded tool column with the shapes group open, to review it
            if std::env::var("CNCCRAFT_FOLD_TOOLS").is_ok() {
                app.tools_open = false;
                app.flyout = Some((2, Pos2::ZERO));
            }
            // the export window (with the choice of files when the toolpaths need more than one tool)
            if std::env::var("CNCCRAFT_SHOW_EXPORT").is_ok() {
                app.export_dialog = true;
            }
            // the window exporting the drawing, with the given format ("dxf" or "svg")
            if let Ok(format) = std::env::var("CNCCRAFT_SHOW_EXPORT_FILE") {
                app.export_format = crate::export::FORMATS.iter().position(|f| f.extension == format).unwrap_or(0);
                app.open_export_file();
            }
            // and the finished carving in 3D, to review the preview
            if std::env::var("CNCCRAFT_SHOW_3D").is_ok() {
                app.start_preview(false);
            }
            // with the G-code overlay: the machine's moves as the post-processor writes them
            if std::env::var("CNCCRAFT_SHOW_GCODE").is_ok() {
                app.paths_in_3d = true;
            }
            // a short caption over the window for the help screenshots (set through the same overlay
            // the script engine uses), so a picture says what it shows
            if let Ok(caption) = std::env::var("CNCCRAFT_CAPTION") {
                if !caption.is_empty() {
                    let _ = app.agent_set_overlay(&cc.egui_ctx, OverlaySlot::Title, &caption, Some(0.0), None, None, Some("#1f2937d0"), Some(34.0), None, None);
                }
            }
            // a couple of construction lines, to review them on the ruler
            if std::env::var("CNCCRAFT_SHOW_GUIDES").is_ok() {
                app.doc.guides.push(crate::guides::Guide::new(crate::guides::new_guide_id(), crate::guides::GuideAxis::Vertical, 120.0));
                // the horizontal one follows a formula: it must end up at half the board's length
                let mut by_formula = crate::guides::Guide::new(crate::guides::new_guide_id(), crate::guides::GuideAxis::Horizontal, 80.0);
                by_formula.expr = Some("platte_l/2".into());
                app.doc.guides.push(by_formula);
                app.vars_dirty = true;
                // and locked, to review how locked lines step back
                if std::env::var("CNCCRAFT_GUIDES_LOCKED").is_ok() {
                    app.doc.guides_locked = true;
                    app.guide_selected = None;
                }
                app.guide_selected = app.doc.guides.first().map(|g| g.id);
            }
        }
        app.mark_clean();
        // unsaved work a program left behind is offered back, and this one keeps its own (#94);
        // WHY not in the screenshot and self-test runs: they must neither find nor leave copies
        if app.shot.is_none() && app.selftest.is_none() {
            app.recovery = eframe::storage_dir("CncCraft").map(|d| crate::recovery::Store::new(d.join("recovery")));
            if let Some(store) = &app.recovery {
                app.left_behind = store.left_behind();
                app.keeper = store.keep().ok();
            }
        }
        // look for a newer release in the background (not in the screenshot or self-test runs,
        // and not when the user turned it off in the update dialog)
        if update::checks_at_start(app.update_on_start, app.shot.is_some(), app.selftest.is_some()) {
            app.update.check();
        }
        // find the installed fonts in the background, so the font list opens at once and a project's
        // texts in an installed font are not held up by the search
        std::thread::Builder::new()
            .name("font list".into())
            .spawn(|| {
                shape_edit::fonts::installed();
                shape_edit::fonts::families();
            })
            .ok();
        // a change that is not saved and the question about it, to review them
        if app.shot.is_some() && std::env::var("CNCCRAFT_SHOW_UNSAVED").is_ok() {
            app.add_shape(RectShape::new([60.0, 150.0], 30.0, 20.0));
            app.unsaved = Some(Pending::Close);
        }
        app
    }

    // ---------------- document ----------------

    fn new_id(&self) -> Guid {
        Guid::new()
    }

    /// The document as it is now, for an undo step.
    fn snapshot(&self) -> Document {
        self.doc.state()
    }

    /// The document is about to change: what it is now becomes an undo step.
    fn push_undo(&mut self) {
        let before = self.doc.state();
        self.record(before);
    }

    /// The document changed: `before` (from [`Self::snapshot`]) becomes an undo step.
    fn push_undo_from(&mut self, before: Document) {
        self.record(before);
    }

    /// Change the document in one undo step; returns what the change returns.
    fn change<R>(&mut self, f: impl FnOnce(&mut Document) -> R) -> R {
        let before = self.doc.state();
        let result = f(&mut self.doc);
        self.record(before);
        result
    }

    /// Every undo step goes through here. WHY: a field edit still open (see `field_before`) is
    /// older than this step, so it goes in first; else the two would be undone as one.
    fn record(&mut self, before: Document) {
        if let Some(field) = self.field_before.take() {
            self.history.record(field);
        }
        self.history.record(before);
    }

    fn add_shape(&mut self, shape: impl Into<Shape>) -> Guid {
        let id = self.new_id();
        let mut item = Item::new(id, shape);
        item.layer = self.doc.layers.active;
        // drawing on a switched-off layer switches it on, so the new shape does not vanish
        self.doc.layers.set_visible(self.doc.layers.active, true);
        self.doc.shapes.push(item);
        id
    }

    fn load_example(&mut self) {
        // WHY through `new_job`: the example is a new, unsaved document like any other. It must not
        // keep the file path of what was open before (⌘S would write the example over that project),
        // nor its undo steps, variables, guides or half-open dialogs.
        self.new_job(Job { width: 300.0, height: 200.0, thickness: 18.0, ..Job::default() });
        // the example's layer is marker-yellow, so the "Show G-code motion" bands read nicely
        if let Some(l) = self.doc.layers.list.first_mut() {
            l.colour = crate::layers::PALETTE.len() - 1; // the yellow at the end of the palette
        }
        let frame = self.add_shape(RectShape { corner_radius: 12.0, ..RectShape::new([150.0, 100.0], 270.0, 170.0) });
        let text = self.add_shape(Text::new([150.0, 118.0], "CncCraft", 42.0));
        let hexagon = self.add_shape(Polygon::new([62.0, 52.0], 22.0, 6));
        let pocket = self.add_shape(Ellipse::new([160.0, 52.0], 55.0, 20.0));
        let h1 = self.add_shape(Circle::new([255.0, 160.0], 3.0));
        let h2 = self.add_shape(Circle::new([255.0, 40.0], 3.0));
        let h3 = self.add_shape(Circle::new([245.0, 100.0], 3.0));
        let job = self.doc.job.clone();
        let mut v = default_toolpath("vcarve", &self.lib, &job, vec![text, hexagon]);
        v.name = t!("V-Carving Schrift");
        let mut p = default_toolpath("pocket", &self.lib, &job, vec![pocket]);
        p.name = t!("Tasche Ellipse");
        let mut d = default_toolpath("drill", &self.lib, &job, vec![h1, h2, h3]);
        d.tool = self.lib.pick(&job.material, ToolKind::Drill, 3.0, None);
        d.cut_depth = 8.0;
        let c = default_toolpath("cutout", &self.lib, &job, vec![frame]);
        for tp in [v, p, d, c] {
            self.doc.toolpaths.push(tp);
        }
        self.recompute_all();
        self.edit.selection = vec![hexagon];
        self.mark_clean();
    }

    fn new_job(&mut self, job: Job) {
        self.doc.restore(Document { job, ..Document::default() });
        self.layer_dialog = None;
        self.vars_committed.clear();
        self.var_name_drafts.clear();
        self.var_events.clear();
        self.vars_dirty = true;
        self.pattern_form = None;
        self.guide_drag = None;
        self.guide_selected = None;
        self.guide_edit = None;
        self.guide_press = None;
        self.guide_labels.clear();
        self.align_mode = None;
        self.on_line_mode = None;
        self.fix_mode = None;
        self.tangent_mode = None;
        self.text_fit_pick = None;
        self.dim_mode = None;
        self.distance_edit = None;
        self.calibrate_mode = None;
        self.edit = ShapeEditor::default();
        self.history.clear();
        // a field edit still open belongs to the document that is gone
        self.field_before = None;
        self.editor = None;
        self.sim = None;
        self.path = None;
        self.fitted = false;
        self.start_page = false;
        self.mode = ViewMode::TwoD;
        self.mark_clean();
    }

    /// The document as project text, to tell whether it changed since it was last saved.
    fn project_text(&self) -> String {
        // WHY: a document that can't be written is never the saved one, so it always counts as changed
        self.doc.file_text().unwrap_or_else(|e| format!("unwritable: {e}"))
    }

    /// The document as it is now counts as saved.
    pub(super) fn mark_clean(&mut self) {
        self.saved_text = self.project_text();
        self.discard = false;
        self.dirty_shown = false;
        self.rebase = true;
        self.forget_autosave();
    }

    /// The copy of the unsaved work is of no use any more: the drawing is saved, opened or new.
    fn forget_autosave(&mut self) {
        if self.autosaved.take().is_some() {
            if let Some(keeper) = &self.keeper {
                keeper.clear();
            }
        }
    }

    /// Keep the unsaved work aside every few minutes (#94), in the background. `now` is the app's
    /// clock in seconds.
    fn autosave(&mut self, now: f64) {
        if self.keeper.is_none() || now - self.autosave_checked < AUTOSAVE_SECS {
            return;
        }
        self.autosave_checked = now;
        if !self.is_dirty() {
            // WHY: changes taken back by hand leave nothing to restore
            self.forget_autosave();
            return;
        }
        self.keep_aside();
    }

    /// Write the drawing as it is now to this program's copy, if it changed since the last one.
    fn keep_aside(&mut self) {
        let Some(keeper) = &self.keeper else { return };
        // WHY the checked text: a copy that can't be read back would be of no use at the next start
        let Ok(text) = self.doc.to_file() else { return };
        if self.autosaved.as_ref() != Some(&text) {
            keeper.write(text.clone(), self.path.as_deref());
            self.autosaved = Some(text);
        }
    }

    /// Whether the document changed since it was last saved, opened or created.
    pub(super) fn is_dirty(&self) -> bool {
        !self.discard && self.project_text() != self.saved_text
    }

    /// Do `what` now, or first ask whether to save, if that would lose changes.
    /// Whether there are unsaved changes, looked at now: for the title bar and for the system, which
    /// asks before quitting.
    fn refresh_dirty(&mut self, now: f64) {
        self.dirty_checked = now;
        self.dirty_shown = self.is_dirty();
        crate::quit::set_dirty(self.dirty_shown || self.plugin_window.unsaved());
        // WHY at once and not at the next copy: changes taken back by hand let the system quit the
        // program without asking it, and a copy still there would be offered as lost work
        if !self.dirty_shown {
            self.forget_autosave();
        }
    }

    /// Look at once whether there are unsaved changes when the history told of a change or the
    /// person `acted` (let go of a button, pressed a key, typed).
    // WHY: "Quit" from the Dock and ⌘Q are answered by the system between two frames from the last
    // word it was given; a change just made must be in it at once, not up to half a second later (#62)
    pub(super) fn notice_changes(&mut self, now: f64, acted: bool) {
        if self.dirty_news.try_iter().count() > 0 || acted {
            self.refresh_dirty(now);
        }
    }

    /// Open a project from the list of recent ones, asking first about unsaved changes.
    // WHY: the start page can be shown over a changed drawing (File ▸ Start page); a click on a tile
    // must not throw it away unasked (#11)
    pub(super) fn open_recent(&mut self, path: PathBuf) {
        self.guarded(None, Pending::OpenRecent(path));
    }

    pub(super) fn guarded(&mut self, ctx: Option<&egui::Context>, what: Pending) {
        if self.is_dirty() {
            self.unsaved = Some(what);
        } else {
            self.run_pending(ctx, what);
        }
    }

    fn run_pending(&mut self, ctx: Option<&egui::Context>, what: Pending) {
        let was_close = what == Pending::Close;
        match what {
            Pending::Close => {
                self.discard = true;
                if let Some(ctx) = ctx {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            // a new job starts without a material: the person has to choose one
            // a new job starts from the last one set up (its material only while it still exists);
            // the very first one starts without a material: the person has to choose one
            Pending::NewJob => {
                let mut job = self.last_job.clone().unwrap_or_else(|| Job { material: String::new(), ..Job::default() });
                if self.materials.get(&job.material).is_none() {
                    job.material = String::new();
                }
                self.job_dialog = Some((job, true));
            }
            Pending::Open => self.open_project(),
            Pending::OpenRecent(path) => self.open_path(path),
            Pending::NewJobWith(job) => {
                self.new_job(job);
                self.start_page = false;
            }
            Pending::Example => self.load_example(),
            Pending::Restore(left) => self.restore_left(left),
        }
        if !was_close {
            // leaving things as they are (a cancelled window) keeps the warning for later
            self.discard = false;
        }
    }

    /// A window that asks something and must be answered first is open.
    pub(super) fn modal_open(&self) -> bool {
        self.unsaved.is_some() || !self.left_behind.is_empty() || self.after_thumb.is_some() || self.export_dialog || self.export_file || self.job_dialog.is_some() || self.about || self.calibrate_mode.as_ref().is_some_and(|m| m.second.is_some())
    }

    /// Drop everything that is being typed or drawn, and the pop-ups: the floating value fields and
    /// the lists sit above windows, so they would cover the question. What was typed but not yet
    /// taken over is dropped, as with Esc.
    pub(super) fn abort_inputs(&mut self) {
        let active = self.dims.is_some() || self.distance_edit.is_some() || self.drawing.is_some() || !self.poly.is_empty() || self.edit.is_busy() || self.layer_open || self.flyout.is_some();
        if !active {
            return;
        }
        self.dims = None;
        self.distance_edit = None;
        self.drawing = None;
        self.poly.clear();
        if self.edit.is_busy() {
            self.edit.cancel(&mut self.doc.shapes);
            if self.gesture_undo {
                self.history.take_back();
                self.gesture_undo = false;
            }
        }
        self.layer_open = false;
        self.flyout = None;
    }

    /// The question about more than one tool: everything in one file, or one file for each tool.
    fn delete_selection(&mut self) {
        // a selected construction line (picked on the ruler) is deleted first; its shapes stay
        if self.delete_selected_guide() {
            return;
        }
        let sel = std::mem::take(&mut self.edit.selection);
        self.delete_shapes(&sel);
    }

    /// Delete the shapes `sel`, with what hangs on them alone (offset ghosts, pattern copies,
    /// guide attachments). One undo step.
    pub(in crate::app) fn delete_shapes(&mut self, sel: &[Guid]) {
        if sel.is_empty() {
            return;
        }
        self.push_undo();
        self.doc.shapes.retain(|s| !sel.contains(&s.id));
        // deleting an offset ghost (or its source) drops the whole relation, so the ghost does not
        // come back on the next sync; a deleted source would orphan it anyway
        self.doc.cons.offsets.retain(|o| !sel.contains(&o.ghost) && !sel.contains(&o.source));
        self.sync_offsets();
        // a deleted pattern source takes its children (and the pattern record) with it
        self.sync_patterns();
        self.edit.retain_existing(&self.doc.shapes);
        self.prune_guide_attachments();
        self.recompute_all();
    }

    /// The selected shapes, in the order they were selected.
    fn selected_shapes(&self) -> Vec<Shape> {
        self.edit.selection.iter().filter_map(|id| self.doc.shapes.iter().find(|s| s.id == *id)).map(|s| s.shape.clone()).collect()
    }

    /// Where the selection's centre mark (the move handle) sits, in world coordinates. The editor
    /// decides: normally the middle of the bounding box, but a single arc puts it on the circle's
    /// centre, which can lie outside the box. `lo`/`hi` are the selection bounds already to hand.
    fn selection_centre(&self, lo: Pt, hi: Pt) -> Pt {
        self.edit.centre_mark(&self.doc.shapes).unwrap_or([(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0])
    }

    /// Replace every selected shape by `f(shape)`, keeping its id, as one undo step.
    fn map_selected(&mut self, f: impl Fn(&Shape) -> Shape) {
        if self.edit.selection.is_empty() {
            return;
        }
        self.push_undo();
        for it in self.doc.shapes.iter_mut().filter(|s| self.edit.selection.contains(&s.id)) {
            it.shape = f(&it.shape);
        }
        // a transformed pattern source rebuilds its children to match
        self.sync_patterns();
        self.edit.retain_existing(&self.doc.shapes);
    }

    fn mirror(&mut self, flip: Flip) {
        let Some(axis) = ops::group_center(&self.selected_shapes()) else { return };
        self.map_selected(|s| s.mirrored(axis, flip));
        // an imported shape remembers it, so reading its file again mirrors that too
        for it in self.doc.shapes.iter_mut().filter(|s| self.edit.selection.contains(&s.id)) {
            if let Some(source) = &mut it.source {
                source.flipped(flip);
            }
        }
    }

    /// Turn the selection by `deg` (anticlockwise) about its middle, as one undo step. A text stays
    /// a text and a plugin's shape stays linked to its plugin: both only lie turned.
    fn rotate(&mut self, deg: f64) {
        if self.doc.cons.pins_angle(&self.doc.shapes, &self.edit.selection) {
            return;
        }
        let Some(about) = ops::group_center(&self.selected_shapes()) else { return };
        // WHY: not map_selected — a typed size must become a binding inside the same undo step,
        // and before the turn (afterwards its corners no longer tell width from height)
        self.push_undo();
        self.free_sizes_to_turn();
        for it in self.doc.shapes.iter_mut().filter(|s| self.edit.selection.contains(&s.id)) {
            it.shape = it.shape.rotated(about, deg);
            if let Some(source) = &mut it.source {
                source.turned(deg);
            }
        }
        self.sync_patterns();
        self.edit.retain_existing(&self.doc.shapes);
        // WHY: the quarter turn goes about the box's middle, not the rotate session's pivot
        self.edit.forget_turning();
    }

    /// The selection is about to turn: its typed widths and heights become size bindings (see
    /// `ConstraintSet::free_sizes_to_turn`). Call after the undo step is taken.
    pub(super) fn free_sizes_to_turn(&mut self) {
        let ids = self.edit.selection.clone();
        self.doc.cons.free_sizes_to_turn(&mut self.doc.shapes, &ids);
    }

    fn to_curves(&mut self) {
        // a plugin's shape becomes its outlines, each a shape of its own
        if self.doc.shapes.iter().any(|s| self.edit.selection.contains(&s.id) && matches!(s.shape, Shape::Generated(_))) {
            self.unlink_plugin_shapes();
        }
        let chosen = self.edit.selection.clone();
        if self.doc.shapes.iter().all(|s| !chosen.contains(&s.id) || (s.fitted.is_none() && s.shape.to_curves() == s.shape)) {
            return;
        }
        self.change(|doc| {
            for it in doc.shapes.iter_mut().filter(|s| chosen.contains(&s.id)) {
                // a poured text becomes its letters as they are poured, and lets go of its outline
                if !it.bake_fitted() {
                    it.shape = it.shape.to_curves();
                }
            }
            doc.cons.text_fits.retain(|f| !chosen.contains(&f.text));
        });
        // a transformed pattern source rebuilds its children to match
        self.sync_patterns();
        self.edit.retain_existing(&self.doc.shapes);
        self.drop_bindings_of_selection();
    }

    fn duplicate(&mut self) {
        let clip = self.make_clip(&self.edit.selection.clone());
        self.paste_clip(&clip);
    }

    // ---------------- coordinates ----------------

    fn to_screen(&self, p: Pt) -> Pos2 {
        Pos2::new(self.origin.x + p[0] as f32 * self.zoom, self.origin.y - p[1] as f32 * self.zoom)
    }

    fn to_mm(&self, p: Pos2) -> Pt {
        [((p.x - self.origin.x) / self.zoom) as f64, ((self.origin.y - p.y) / self.zoom) as f64]
    }

    /// Zoom by `factor`, keeping the point of the drawing under `p` (screen) where it is.
    fn zoom_about(&mut self, p: Pos2, factor: f32) {
        let before = self.to_mm(p);
        self.zoom = (self.zoom * factor).clamp(0.05, 200.0);
        let after = self.to_screen(before);
        self.origin += p - after;
    }

    fn fit(&mut self, rect: Rect) {
        let m = 50.0;
        self.zoom = ((rect.width() - 2.0 * m) / self.doc.job.width as f32).min((rect.height() - 2.0 * m) / self.doc.job.height as f32).max(0.05);
        let c = rect.center();
        self.origin = Pos2::new(c.x - self.doc.job.width as f32 * self.zoom / 2.0, c.y + self.doc.job.height as f32 * self.zoom / 2.0);
        self.fitted = true;
    }

    /// Pick distances in millimetres for the current zoom: 8 px to grab, handles 4 px outside.
    /// Snapping for this frame: the pixel radius in mm at the current zoom. Snap targets are the
    /// elements' and groups' own geometry only (the workpiece itself is not a snap anchor).
    /// Whether a mode that picks points and lines is on — the dimension (D), level/upright (H),
    /// point-on-line (K) or tangent (G) mode. Its clicks pick; nothing can be moved or resized.
    fn picking_mode(&self) -> bool {
        self.dim_mode.is_some() || self.align_mode.is_some() || self.on_line_mode.is_some() || self.fix_mode.is_some() || self.tangent_mode.is_some() || self.text_fit_pick.is_some() || self.offset_mode()
    }

    fn update_snapping(&mut self) {
        // whole pixels between the slider's limits
        self.snap_radius_px = self.snap_radius_px.round().clamp(SNAP_RADIUS_MIN_PX, SNAP_RADIUS_MAX_PX);
        let policies = shape_edit::SnapPolicies { geometry: self.snap_to_geometry, center: self.snap_to_center, gap: self.snap_to_gap };
        // WHY a grid of its own in inches: 5 mm steps would snap an inch drawing to odd numbers
        let grid = if self.doc.unit() == shape_edit::units::Unit::Inch { INCH_GRID_SPACING } else { self.grid_spacing };
        self.edit.snapping = Snapping { policies, grid: self.snap_grid.then_some(grid), radius: self.snap_radius_px / self.zoom as f64 };
        self.edit.angle_step = ANGLE_STEP;
    }

    /// Snap a drawing tool's point and remember what it caught, for the marker.
    fn snap(&mut self, p: Pt) -> Pt {
        let (q, kind) = self.edit.snap_free(&self.doc.shapes, p);
        self.snap_mark = kind.map(|k| (q, k));
        q
    }

    fn view(&self) -> View {
        View { tolerance: 8.0 / self.zoom as f64, handle_pad: 4.0 / self.zoom as f64 }
    }

    fn edit_tool(&self) -> EditTool {
        if self.tool == DrawTool::NodeEdit {
            EditTool::Nodes
        } else {
            EditTool::Select
        }
    }

    // ---------------- UI ----------------

    fn do_undo(&mut self) {
        // a field edit still open is a step of its own: it is the one taken back first
        if let Some(field) = self.field_before.take() {
            self.history.record(field);
        }
        if self.history.undo(&mut self.doc) {
            self.after_history_change();
        }
    }

    fn do_redo(&mut self) {
        // an open field edit is new work: it ends what could be done again, as any change does
        if let Some(field) = self.field_before.take() {
            self.history.record(field);
        }
        if self.history.redo(&mut self.doc) {
            self.after_history_change();
        }
    }

    /// An undo or redo put another document in place: what the window keeps of it follows (the
    /// selection, the chosen toolpath, the simulation, the worked-out values).
    fn after_history_change(&mut self) {
        // WHY: the names the variables dialog remembers (to tell a rename) may not be those of the
        // variables put back; it reads them afresh
        self.vars_committed.clear();
        self.var_name_drafts.clear();
        self.var_events.clear();
        self.edit.retain_existing(&self.doc.shapes);
        // WHY: the shapes went back, the angle turned in the rotate mode with them
        self.edit.forget_turning();
        self.tp_selected = self.tp_selected.filter(|&i| i < self.doc.toolpaths.len());
        self.sim = None;
        self.vars_dirty = true;
        self.recompute_all();
    }

    /// The fields of several selected shapes (a group): typed, they move it, or scale it about its
    /// middle.
    fn selection_fields(&mut self, ui: &mut egui::Ui) {
        let Some((lo, hi)) = selection_bounds(&self.doc.shapes, &self.edit.selection) else { return };
        let Some((c, size)) = crate::props::bounds(ui, lo, hi) else { return };
        // only now, when something changed: not a copy of the whole document every frame
        let before = self.snapshot();
        let was = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
        let factor = |now: f64, then: f64| if then > 1e-9 { now / then } else { 1.0 };
        let (sx, sy) = (factor(size[0], hi[0] - lo[0]), factor(size[1], hi[1] - lo[1]));
        let ids = self.edit.selection.clone();
        for it in self.doc.shapes.iter_mut().filter(|s| ids.contains(&s.id)) {
            it.shape = it.shape.scaled(was, sx, sy).translated(c[0] - was[0], c[1] - was[1]);
        }
        // a pattern source in it rebuilds its copies to match
        self.sync_patterns();
        self.field_changed(ui.ctx(), before);
        self.recompute_all();
    }

    /// Whether a field edit is still going on: a value being dragged, or a field being typed in.
    fn field_edit_going_on(ctx: &egui::Context) -> bool {
        ctx.input(|i| i.pointer.any_down()) || ctx.memory(|m| m.focused().is_some())
    }

    /// A field changed the document; `before` is the document as it was before this frame's change.
    /// A whole drag, or all the typing in a field, is one undo step: the document before its first
    /// change is kept until the edit is over (see [`Self::commit_field_edit`]).
    pub(super) fn field_changed(&mut self, ctx: &egui::Context, before: Document) {
        let before = self.field_before.take().unwrap_or(before);
        if Self::field_edit_going_on(ctx) {
            self.field_before = Some(before);
        } else {
            self.record(before);
        }
    }

    /// Each frame: a field edit is over (the mouse let go, the field left), so it becomes its undo
    /// step. (The frame it ends in changes nothing itself, so the field would not notice it.)
    fn commit_field_edit(&mut self, ctx: &egui::Context) {
        if self.field_before.is_some() && !Self::field_edit_going_on(ctx) {
            if let Some(before) = self.field_before.take() {
                self.history.record(before);
            }
        }
    }

    fn properties(&mut self, ui: &mut egui::Ui) {
        // a chosen pattern (its marker clicked) shows its own values, as a chosen shape does
        if let Some(distance::LabelTarget::Pattern(group)) = self.selected_constraint {
            if self.doc.patterns.iter().any(|p| p.group == group) {
                self.pattern_properties(ui, group);
                return;
            }
        }
        match self.edit.selection.len() {
            0 => {
                ui.label(egui::RichText::new(t!("Nichts ausgewählt. Klicke eine Form an oder ziehe einen Rahmen.")).color(muted()));
                return;
            }
            1 => {}
            n => {
                // one group, as a click on it selects it: it is named so
                let tops: Vec<Option<Guid>> = self.doc.shapes.iter().filter(|s| self.edit.selection.contains(&s.id)).map(|s| s.groups.last().copied()).collect();
                let one_group = tops.first().is_some_and(|g| g.is_some() && tops.iter().all(|t| t == g));
                let heading = if one_group { t!("Gruppe (%{n} Formen)", n = n) } else { t!("%{n} Formen ausgewählt", n = n) };
                crate::props::heading(ui, &heading);
                self.selection_fields(ui);
                self.import_section(ui);
                return;
            }
        }
        let id = self.edit.selection[0];
        let Some(idx) = self.doc.shapes.iter().position(|s| s.id == id) else { return };
        // what is wrong with the shape, above its fields; a click opens all the problems
        let subject = cnc_core::issues::Subject::Shape(id);
        let mut open = false;
        for issue in self.issues.iter().filter(|i| i.about.contains(&subject)) {
            let row = ui.horizontal_top(|ui| {
                let height = ui.text_style_height(&egui::TextStyle::Body);
                let (mark, _) = ui.allocate_exact_size(Vec2::new(crate::widgets::issue_badge::SIZE + 4.0, height), Sense::hover());
                crate::widgets::issue_badge::paint(ui.painter(), mark.center(), issue.severity);
                ui.add(egui::Label::new(egui::RichText::new(&issue.text).color(crate::widgets::issue_badge::colour(issue.severity))).wrap());
            });
            open |= row.response.interact(Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).clicked();
        }
        if open {
            self.open_issues(Some(subject));
        }
        // WHY the shape alone: copying the whole document every frame (images included) only to
        // throw it away when nothing was typed; the document before is put together on a change
        let before_item = self.doc.shapes[idx].clone();
        let texts = self.size_texts(id);
        let vars = self.doc.derived.vars_resolved.clone();
        let check = |text: &str| fields::size_value(text, &vars);
        let centre = crate::props::centre_is_box_middle(&self.doc.shapes[idx].shape).then(|| {
            let c = shape_edit::constraints::point_of(&self.doc.shapes[idx], 4).unwrap_or([0.0, 0.0]);
            [self.centre_text(id, true).unwrap_or_else(|| shape_edit::units::num(c[0])), self.centre_text(id, false).unwrap_or_else(|| shape_edit::units::num(c[1]))]
        });
        let mut sizes = crate::props::Sizes { texts, check: &check, taken: vec![], centre, centre_taken: vec![], id: egui::Id::new("props_sizes").with(id) };
        if crate::props::edit(ui, &mut self.doc.shapes[idx].shape, &mut self.font_picker, &mut sizes) {
            let mut before = self.snapshot();
            before.shapes[idx] = before_item.clone();
            // dragged in the panel: a size that changed is a plain number now, its formula would
            // only undo it; the others keep theirs
            let now = self.doc.shapes[idx].shape.dimensions();
            let was = before_item.shape.dimensions();
            self.doc.shapes[idx].bound.retain(|(d, _)| now.iter().find(|(n, _)| n == d) == was.iter().find(|(w, _)| w == d));
            self.field_changed(ui.ctx(), before);
        }
        // typed into a size: the same as typing it into the size field in the drawing (#40)
        if !sizes.taken.is_empty() || !sizes.centre_taken.is_empty() {
            let before = self.snapshot();
            for (dim, text) in sizes.taken {
                if let Ok(v) = fields::size_value(&text, &vars) {
                    self.set_dimension(idx, dim, v, Some(text));
                }
            }
            // a typed middle: the shape goes there, and a distance from the plate's edge holds it,
            // as with a typed width or height
            for (along_x, text) in sizes.centre_taken {
                if let (Ok(v), Some(c)) = (fields::size_value(&text, &vars), shape_edit::constraints::point_of(&self.doc.shapes[idx], 4)) {
                    let it = &mut self.doc.shapes[idx];
                    *it = if along_x { it.translated(v - c[0], 0.0) } else { it.translated(0.0, v - c[1]) };
                    self.upsert_centre_constraint(id, along_x, text);
                }
            }
            self.propagate_source_dims(id);
            self.field_changed(ui.ctx(), before);
        }
        // a text can be poured into a closed outline ("Envelope")
        if matches!(self.doc.shapes[idx].shape, shape_edit::Shape::Text(_)) {
            self.text_fit_section(ui, id);
        }
        self.plugin_section(ui, id);
        self.import_section(ui);
    }

    /// The shapes of `ids` that `tp` can work on (drilling: only those with a circle), so a
    /// toolpath never holds a shape it leaves out.
    pub(crate) fn taken_by(&self, tp: &Toolpath, ids: &[Guid]) -> Vec<Guid> {
        ids.iter().copied().filter(|id| self.doc.shapes.iter().find(|s| s.id == *id).is_some_and(|s| tp.takes(s))).collect()
    }

    /// The open toolpath form takes the selection as its vectors: pattern children stand for
    /// their source, shapes it can't work on (drilling: no circle) drop out of the selection too.
    fn editor_takes_selection(&mut self) {
        let Some(ed) = &self.editor else { return };
        let mut ids: Vec<Guid> = Vec::new();
        for id in self.edit.selection.clone() {
            let bind = self.pattern_source_of(id).unwrap_or(id);
            if !ids.contains(&bind) {
                ids.push(bind);
            }
        }
        let taken = self.taken_by(&ed.tp, &ids);
        let parts: Vec<_> = self.chosen_parts().into_iter().filter(|p| taken.contains(&p.shape)).collect();
        self.edit.selection = taken.clone();
        if let Some(ed) = &mut self.editor {
            ed.tp.shape_ids = taken;
            ed.tp.parts = parts;
        }
    }

    /// A click at `p` while the toolpath form is open: the shape there goes into the selection, or
    /// out of it when it was in (as a Shift-click does); a click beside every shape changes nothing.
    fn click_into_toolpath(&mut self, p: Pt) {
        let view = self.view();
        let before = self.edit.selection.clone();
        self.edit.press(&self.doc.shapes, p, view, shape_edit::Tool::Select, true);
        self.edit.release(&self.doc.shapes);
        self.click_outline(p, view.tolerance, true, &before);
        // a ghost child of a pattern (frozen, the editor passes it by) stands for its source
        if self.edit.selection == before {
            if let Some(src) = self.pattern_child_source_at(p, view) {
                match self.edit.selection.iter().position(|id| *id == src) {
                    Some(i) => drop(self.edit.selection.remove(i)),
                    None => self.edit.selection.push(src),
                }
            }
        }
    }

    fn open_editor(&mut self, kind: &'static str) {
        // a toolpath binds to pattern sources, never to children: a child in the selection is
        // replaced by its source, and duplicates are dropped, so one toolpath covers the grid
        let mut ids: Vec<Guid> = Vec::new();
        for id in self.edit.selection.clone() {
            let bind = self.pattern_source_of(id).unwrap_or(id);
            if !ids.contains(&bind) {
                ids.push(bind);
            }
        }
        let mut tp = default_toolpath(kind, &self.lib, &self.doc.job, ids);
        tp.shape_ids = self.taken_by(&tp, &tp.shape_ids);
        tp.parts = self.chosen_parts().into_iter().filter(|p| tp.shape_ids.contains(&p.shape)).collect();
        // the selection shows what the toolpath cuts (a rectangle left out of a drilling is
        // unselected)
        self.edit.selection = tp.shape_ids.clone();
        self.editor = Some(Editor::new(tp, None, kind));
    }

    /// Draw one equal-spacing guide from the gap policy: a double-headed arrow across the gap with
    /// the distance in millimetres on a small chip at its middle (like the green gap arrows in a
    /// layout tool).
    fn draw_gap_guide(&self, painter: &egui::Painter, gap: &shape_edit::GapGuide) {
        let col = crate::theme::snap_guide();
        let (a, b) = (self.to_screen(gap.from), self.to_screen(gap.to));
        let stroke = Stroke::new(1.3_f32, col);
        painter.line_segment([a, b], stroke);
        // little arrow heads pointing outward at each end
        let dir = (b - a).normalized();
        for (tip, d) in [(a, -dir), (b, dir)] {
            let n = Vec2::new(-d.y, d.x);
            painter.line_segment([tip, tip - d * 5.0 + n * 3.0], stroke);
            painter.line_segment([tip, tip - d * 5.0 - n * 3.0], stroke);
        }
        // the measured distance, on a chip so it stays readable over the drawing
        let mid = a + (b - a) * 0.5;
        let text = format!("{:.2}", gap.len);
        let galley = painter.layout_no_wrap(text, FontId::proportional(11.0), col);
        let pad = Vec2::new(4.0, 1.5);
        let rect = Rect::from_center_size(mid, galley.size() + pad * 2.0);
        painter.rect(rect, 3.0, crate::theme::SHEET_LABEL, Stroke::new(1.0_f32, col));
        painter.galley(rect.min + pad, galley, col);
    }

    fn canvas(&mut self, ui: &mut egui::Ui) {
        let (resp, painter) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
        let rect = resp.rect;
        let old = self.canvas_rect;
        if self.fitted && old.width() > 0.0 && old.height() > 0.0 && (old.width() != rect.width() || old.height() != rect.height()) {
            let half_w = self.doc.job.width as f32 * self.zoom / 2.0;
            let half_h = self.doc.job.height as f32 * self.zoom / 2.0;
            let cx = self.origin.x + half_w;
            let cy = self.origin.y - half_h;
            let rel_x = (cx - old.left()) / old.width();
            let rel_y = (cy - old.top()) / old.height();
            let new_cx = rect.left() + rel_x * rect.width();
            let new_cy = rect.top() + rel_y * rect.height();
            self.origin = Pos2::new(new_cx - half_w, new_cy + half_h);
        }
        self.canvas_rect = rect;
        if !self.fitted {
            self.fit(rect);
        }
        // zoom and pan: a mouse wheel zooms, two fingers on a trackpad pan, a pinch or ⌘ + scroll zooms (#79)
        if resp.hovered() {
            let (scroll, zoom_delta, pos, wheel) = ui.input(|i| (i.smooth_scroll_delta, i.zoom_delta(), i.pointer.hover_pos(), navigation::wheel_scrolled(&i.events)));
            // WHY remembered: a wheel's notch is spread over the next frames, which bring no event of their own
            if let Some(wheel) = wheel {
                self.scroll_by_wheel = wheel;
            }
            let moved = navigation::scroll_move(scroll, self.scroll_by_wheel);
            self.origin += moved.pan;
            let factor = zoom_delta * moved.zoom;
            if factor != 1.0 {
                if let Some(p) = pos {
                    self.zoom_about(p, factor);
                }
            }
        }
        if resp.dragged_by(egui::PointerButton::Middle) || resp.dragged_by(egui::PointerButton::Secondary) {
            self.origin += resp.drag_delta();
        }
        // Space held: the left button moves the view, as in most drawing programs (#112). A drag
        // begun so keeps moving it until the button is let go, even if Space is let go first.
        let space_held = ui.input(|i| i.key_down(egui::Key::Space)) && !ui.ctx().wants_keyboard_input() && !dialogs::any_open(ui.ctx());
        if space_held && resp.drag_started_by(egui::PointerButton::Primary) {
            self.space_drag = true;
        }
        if self.space_drag {
            self.origin += resp.drag_delta();
            self.space_panned = true;
            if !ui.input(|i| i.pointer.primary_down()) {
                self.space_drag = false;
            }
        }
        let space_pans = self.space_drag || (space_held && resp.hovered());
        let mouse = resp.hover_pos().map(|p| self.to_mm(p));
        self.mouse_mm = mouse;

        // the worksheet under the design (board, grid…), each a decoration of its own
        self.sheet.paint(sheet::Layer::Under, &self.sheet_view(rect), &painter);

        // reference images on visible image layers
        for layer in &self.doc.layers.list {
            if !layer.visible { continue; }
            let Some(ib) = layer.as_image() else { continue; };
            if ib.image.bytes.is_empty() { continue; }
            let lid = layer.id;
            let needs_texture = !self.image_textures.contains_key(&lid);
            if needs_texture {
                if let Ok(decoded) = image::load_from_memory(&ib.image.bytes) {
                    let rgba = decoded.to_rgba8();
                    let size = [rgba.width() as usize, rgba.height() as usize];
                    let tex = ui.ctx().load_texture(
                        format!("layer_img_{lid}"),
                        egui::ColorImage::from_rgba_unmultiplied(size, &rgba),
                        egui::TextureOptions::LINEAR,
                    );
                    self.image_textures.insert(lid, (tex, [rgba.width(), rgba.height()]));
                }
            }
            if let Some((tex, _)) = self.image_textures.get(&lid) {
                let Some(r) = self.doc.shapes.iter().find_map(|s| match &s.shape {
                    Shape::RefImage(r) if r.layer_id == lid => Some(r),
                    _ => None,
                }) else {
                    continue;
                };
                let alpha = (layer.opacity * 255.0) as u8;
                let tint = Color32::from_rgba_unmultiplied(255, 255, 255, alpha);
                // the picture's own corners, as it lies (it may be turned): two triangles over them
                let mut mesh = egui::Mesh::with_texture(tex.id());
                let uv = [Pos2::new(0.0, 0.0), Pos2::new(1.0, 0.0), Pos2::new(1.0, 1.0), Pos2::new(0.0, 1.0)];
                for (corner, uv) in r.corners().into_iter().zip(uv) {
                    mesh.vertices.push(egui::epaint::Vertex { pos: self.to_screen(corner), uv, color: tint });
                }
                mesh.add_triangle(0, 1, 2);
                mesh.add_triangle(0, 2, 3);
                painter.add(egui::Shape::mesh(mesh));
            }
        }

        // the cutter paths as coloured bands, under the shapes, when "Show G-code motion" is on
        // (the 2D counterpart of the 3D G-code overlay)
        if self.paths_in_3d {
            self.draw_toolpath_bands(&painter);
        }

        // shapes
        let view = self.view();
        let hover_id = if self.tool == DrawTool::Select && !self.edit.is_busy() { mouse.and_then(|m| self.edit.shape_under(&self.doc.shapes, m, view)) } else { None };
        // always, as in Fusion 360: edges that are still free are blue, edges whose length was set
        // (a size typed in or from a variable, a distance on the shape) black
        let mark_free = true;
        let free_edge = Color32::from_rgb(0x4f, 0x86, 0xd6);
        // a ring or a line shows its selection as a solid line, not in marching dashes
        let solid_selection = !self.edit.style(&self.doc.shapes).boxed();
        // dragged shapes that would snap onto a construction line if released now show it: they
        // turn the guides' red (and the guide they'd hang on is drawn thicker)
        let snaps = !self.guide_snap_preview().is_empty();
        for s in self.doc.shapes.iter().filter(|s| !s.hidden) {
            // pattern children are drawn as ghosts (60 %) of their source, so the live source stands out
            let child_alpha = if self.pattern_of_child(s.id).is_some() || self.is_offset_ghost(s.id) { 0.6 } else { 1.0 };
            let layer_alpha = self.doc.layers.opacity(s.layer) * child_alpha;
            // RefImage shapes are rendered as textures above; only draw their selection outline
            if matches!(&s.shape, Shape::RefImage(_)) {
                if self.edit.selection.contains(&s.id) || Some(s.id) == hover_id {
                    let sel = self.edit.selection.contains(&s.id);
                    let col = if sel { SELECT } else { Color32::from_rgb(0xd0, 0x40, 0x40) };
                    for c in s.shape.contours() {
                        let mut pts: Vec<Pos2> = c.pts.iter().map(|p| self.to_screen(*p)).collect();
                        if c.closed && !pts.is_empty() { pts.push(pts[0]); }
                        painter.extend(egui::Shape::dashed_line(&pts, Stroke::new(1.5_f32, col), 6.0, 4.0));
                    }
                }
                continue;
            }
            let sel = self.edit.selection.contains(&s.id);
            let base = if mark_free { free_edge } else { Color32::BLACK };
            let col = if sel { SELECT } else if Some(s.id) == hover_id { Color32::from_rgb(0xd0, 0x40, 0x40) } else { base };
            let col = col.gamma_multiply(layer_alpha);
            for c in s.outlines() {
                let mut pts: Vec<Pos2> = c.pts.iter().map(|p| self.to_screen(*p)).collect();
                if c.closed && !pts.is_empty() {
                    pts.push(pts[0]);
                }
                if sel && snaps {
                    painter.add(egui::Shape::line(pts, Stroke::new(2.5_f32, guides::guide_colour())));
                } else if sel && solid_selection {
                    painter.add(egui::Shape::line(pts, Stroke::new(SELECTED_OUTLINE_WIDTH, col)));
                } else if sel {
                    painter.extend(egui::Shape::dashed_line(&pts, Stroke::new(1.5_f32, col), 6.0, 4.0));
                } else {
                    painter.add(egui::Shape::line(pts, Stroke::new(1.3_f32, col)));
                }
            }
            if mark_free {
                for (p, q) in shape_edit::constraints::fixed_edges(s, &self.doc.cons.distances) {
                    painter.line_segment([self.to_screen(p), self.to_screen(q)], Stroke::new(2.0_f32, Color32::BLACK));
                }
            }
        }

        self.draw_chosen_parts(&painter);
        self.paint_hovered_outlines_2d(&painter);
        self.paint_issue_subjects(&painter);

        // the selection, as the selected shape's class shows it: a box with eight handles, a ring
        // with four, or an open vector's own nodes and segments
        let style = self.edit.style(&self.doc.shapes);
        let visible_handles = self.edit.visible_handles(&self.doc.shapes);
        if let Some((lo, hi)) = selection_bounds(&self.doc.shapes, &self.edit.selection) {
            let pad = view.handle_pad;
            let r = Rect::from_two_pos(self.to_screen([lo[0] - pad, lo[1] - pad]), self.to_screen([hi[0] + pad, hi[1] + pad]));
            if style.boxed() {
                painter.rect_stroke(r, 0.0, Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0xe0, 0x20, 0xa0, 120)));
            } else if style == shape_edit::SelectionStyle::Driven {
                // a driven shape (resizable=false: a poured text, an offset ghost): a dashed ant-line
                // box with no resize handles — it may be moved, not resized
                let corners = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
                painter.extend(egui::Shape::dashed_line(&corners, Stroke::new(1.0_f32, CONSTRAINT.gamma_multiply(0.6)), 6.0, 4.0));
            }
            // sides whose size is tied to a variable are constraints: solid blue, no handle works there
            let (lock_x, lock_y) = self.edit.locked_axes(&self.doc.shapes);
            let constraint = Stroke::new(2.0_f32, CONSTRAINT);
            let box_style = style.boxed();
            if lock_x && box_style {
                painter.line_segment([r.left_top(), r.left_bottom()], constraint);
                painter.line_segment([r.right_top(), r.right_bottom()], constraint);
            }
            if lock_y && box_style {
                painter.line_segment([r.left_top(), r.right_top()], constraint);
                painter.line_segment([r.left_bottom(), r.right_bottom()], constraint);
            }
            if self.tool == DrawTool::Select {
                let active = match self.edit.gesture() {
                    Some(Gesture::Resize { handle, .. }) => Some(*handle),
                    _ => None,
                };
                let hover = active.or_else(|| mouse.and_then(|m| self.edit.handle_under(&self.doc.shapes, m, view)));
                let rotating = self.edit.rotate_mode;
                for h in visible_handles.iter().copied() {
                    let p = self.to_screen(handle_point(lo, hi, pad, h));
                    let on = hover == Some(h);
                    if !rotating {
                        let (ax, ay) = h.axes();
                        if (!ax || lock_x) && (!ay || lock_y) {
                            // nothing to drag here: a blue diamond instead of a square handle
                            let d = 5.5;
                            painter.add(egui::Shape::convex_polygon(vec![p + Vec2::new(0.0, -d), p + Vec2::new(d, 0.0), p + Vec2::new(0.0, d), p + Vec2::new(-d, 0.0)], CONSTRAINT, Stroke::new(1.0_f32, Color32::WHITE)));
                        } else {
                            painter.rect(Rect::from_center_size(p, Vec2::splat(if on { 9.0 } else { 7.0 })), 0.0, if on { ACCENT } else { Color32::WHITE }, Stroke::new(1.0_f32, SELECT));
                        }
                    }
                }
                if rotating {
                    let pivot = self.edit.rotate_pivot(&self.doc.shapes).map_or(r.center(), |p| self.to_screen(p));
                    painter.rect_filled(Rect::from_center_size(pivot, Vec2::splat(7.0)), 0.0, INK);
                    if let Some(h) = self.edit.rotate_handle(&self.doc.shapes, view) {
                        let turning = self.edit.rotation_angle().is_some();
                        let over = mouse.is_some_and(|m| dist(m, h) <= view.tolerance);
                        let locked = self.edit.rotate_locked;
                        let on = !locked && (turning || over);
                        let at = self.to_screen(h);
                        // the stem points from the pivot to the knob and stays as long as the knob
                        // has turned (the box round the turned shapes no longer shows that way)
                        let stem = (shape_edit::ROTATE_STEM * 8.0) as f32;
                        let from = at - (at - pivot).normalized() * stem;
                        painter.line_segment([from, at], Stroke::new(1.0_f32, SELECT));
                        rotate_knob(&painter, at, on, locked);
                        if locked && over {
                            // a relation holds the angle: the knob turns nothing
                            ui.ctx().set_cursor_icon(egui::CursorIcon::NotAllowed);
                        } else if on {
                            ui.ctx().set_cursor_icon(if turning { egui::CursorIcon::Grabbing } else { egui::CursorIcon::Grab });
                        }
                    }
                } else if let Some(h) = hover.filter(|h| {
                    let (ax, ay) = h.axes();
                    (!ax || lock_x) && (!ay || lock_y)
                }) {
                    // a locked side: say so instead of offering a resize
                    let _ = h;
                    ui.ctx().set_cursor_icon(egui::CursorIcon::NotAllowed);
                } else if let Some(h) = hover {
                    ui.ctx().set_cursor_icon(match h {
                        Handle::TopLeft | Handle::BottomRight => egui::CursorIcon::ResizeNwSe,
                        Handle::TopRight | Handle::BottomLeft => egui::CursorIcon::ResizeNeSw,
                        Handle::Left | Handle::Right => egui::CursorIcon::ResizeHorizontal,
                        Handle::Top | Handle::Bottom => egui::CursorIcon::ResizeVertical,
                    });
                } else if hover_id.is_some() || matches!(self.edit.gesture(), Some(Gesture::Move { .. })) {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::Move);
                }
                // the shape's own grips (its "selected decoration"): small round handles
                let grip_hover = mouse.and_then(|m| self.edit.grip_under(&self.doc.shapes, m, view));
                let dragging = matches!(self.edit.gesture(), Some(Gesture::Grip { .. }));
                for g in self.edit.grips(&self.doc.shapes) {
                    let on = dragging || grip_hover == Some(g);
                    painter.circle(self.to_screen(g.at), if on { 5.5 } else { 4.5 }, if on { ACCENT } else { Color32::WHITE }, Stroke::new(1.2_f32, SELECT));
                }
                if grip_hover.is_some() || dragging {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
            }
            // the centre mark: a handle that moves the selection.
            // A single arc is special: its centre is the circle's centre, which can sit outside the
            // bounding box, not the box's middle.
            let centre = self.selection_centre(lo, hi);
            let centre_screen = self.to_screen(centre);
            let on_centre = self.tool == DrawTool::Select && !self.edit.rotate_mode && mouse.is_some_and(|m| (m[0] - centre[0]).hypot(m[1] - centre[1]) <= view.tolerance);
            if on_centre {
                painter.circle(centre_screen, 5.0, ACCENT, Stroke::new(1.2_f32, SELECT));
                ui.ctx().set_cursor_icon(egui::CursorIcon::Move);
            } else {
                painter.circle_stroke(centre_screen, 4.0, Stroke::new(1.0_f32, SELECT));
            }
        }
        // an open vector's own selection decoration: its nodes and segments, picked one by one
        // (drawn last, so its handles and cursor win over the shape's move cursor)
        if style == shape_edit::SelectionStyle::Polyline && self.tool == DrawTool::Select && !self.picking_mode() {
            self.draw_polyline_selection(&painter, ui.ctx(), mouse, view);
        }

        // node handles on the selected curves (spline handles, path squares)
        self.draw_node_handles(&painter, mouse, view);
        self.draw_vector_ops(&painter, mouse);
        self.draw_object_op(ui.ctx(), &painter, mouse);
        self.draw_circle_pattern_tool(&painter, mouse);

        // a click in the drawing while sizes are being typed takes them, like Enter; that press
        // does nothing else until the button is let go
        if self.label_press_step(ui.ctx()) || self.accept_distance_on_press(ui.ctx(), rect) || self.accept_offset_on_press(ui.ctx(), rect) || self.accept_dims_on_press(ui.ctx(), rect) {
            self.swallow_press = true;
        }
        if self.swallow_press {
            if ui.input(|i| !i.pointer.any_down()) {
                self.swallow_press = false;
            }
        } else if space_pans {
            // WHY: the left button moves the view now; no tool may take the press as a click or a drag
            ui.ctx().set_cursor_icon(if self.space_drag { egui::CursorIcon::Grabbing } else { egui::CursorIcon::Grab });
        } else {
            let before = (self.edit.selection.clone(), self.parts.clone());
            self.canvas_input(&resp, mouse);
            // WHY: while a toolpath form is open the selection is what the toolpath cuts: a click
            // took a shape in or out, so the toolpath follows at once (no "use selection" step)
            if self.editor.is_some() && (&self.edit.selection, &self.parts) != (&before.0, &before.1) {
                self.editor_takes_selection();
            }
        }

        // a shape dragged just now stands where the pointer put it, not where its constraints want it:
        // hold them again before the dimensions are drawn (else they show the dragged state in red)
        self.apply_constraints();
        // offset ghosts follow their source: rebuild them after the constraints have settled
        self.sync_offsets();

        // what the pointer snapped to
        if let Some((q, kind)) = self.edit.last_snap.or(self.snap_mark) {
            let c = self.to_screen(q);
            let col = crate::theme::snap_guide();
            let line = Stroke::new(1.5_f32, col);
            // alignment guides, as in the draw2d SnapToGeometry/SnapToCenter policies: a dashed line
            // runs the whole width and height through the caught column/row, so it is obvious the
            // shape lined up on existing geometry. While MOVING, x and y snap independently, so each
            // guide is shown on its own (a shape far to the side still lines up on the same height).
            // Grid has its own cross marker, so guides there would only be noise.
            let guide = Stroke::new(1.0_f32, col.gamma_multiply(0.6));
            let r = self.canvas_rect;
            let vline = |x: f32| egui::Shape::dashed_line(&[Pos2::new(x.round() + 0.5, r.top()), Pos2::new(x.round() + 0.5, r.bottom())], guide, 6.0, 4.0);
            let hline = |y: f32| egui::Shape::dashed_line(&[Pos2::new(r.left(), y.round() + 0.5), Pos2::new(r.right(), y.round() + 0.5)], guide, 6.0, 4.0);
            if let Some(snap) = self.edit.move_snap.clone() {
                // a Move drag: show the full-length alignment line only for edge/centre alignment.
                // A gap pull (marked MidPoint) is shown by its own gap arrows instead — painting a
                // line through the box edge there would be misleading, since nothing lines up on it.
                if let Some((x, k)) = snap.x_guide {
                    if k != SnapKind::MidPoint {
                        painter.add(vline(self.to_screen([x, 0.0]).x));
                    }
                }
                if let Some((y, k)) = snap.y_guide {
                    if k != SnapKind::MidPoint {
                        painter.add(hline(self.to_screen([0.0, y]).y));
                    }
                }
                // the gaps we snapped to, painted as labelled double arrows (the chosen gap, and the
                // reference gap it matched)
                for gap in &snap.gaps {
                    self.draw_gap_guide(&painter, gap);
                }
            } else if kind != SnapKind::Grid {
                // a drawing-tool hover: a point caught on both axes
                painter.add(vline(c.x));
                painter.add(hline(c.y));
            }
            match kind {
                SnapKind::Centre => {
                    painter.circle_stroke(c, 5.0, line);
                }
                // a gap pull is marked MidPoint; its feedback is the gap arrows, so draw no point
                // marker or label here (segment midpoints no longer snap, so MidPoint only means gap)
                SnapKind::MidPoint => {}
                SnapKind::Grid => {
                    painter.line_segment([c + Vec2::new(-6.0, 0.0), c + Vec2::new(6.0, 0.0)], line);
                    painter.line_segment([c + Vec2::new(0.0, -6.0), c + Vec2::new(0.0, 6.0)], line);
                }
                SnapKind::Node => {
                    painter.rect_stroke(Rect::from_center_size(c, Vec2::splat(10.0)), 0.0, line);
                }
            }
            if kind != SnapKind::MidPoint {
                let label = match kind {
                    SnapKind::Node => t!("Knoten"),
                    SnapKind::Centre => t!("Mitte"),
                    SnapKind::MidPoint => unreachable!(),
                    SnapKind::Grid => t!("Raster"),
                };
                painter.text(c + Vec2::new(9.0, -9.0), Align2::LEFT_BOTTOM, label, FontId::proportional(11.0), col);
            }
        }

        // rubber band and the shape being drawn
        if let Some((a, b)) = self.edit.band() {
            let r = Rect::from_two_pos(self.to_screen(a), self.to_screen(b));
            painter.rect(r, 0.0, Color32::from_rgba_unmultiplied(0xff, 0xc0, 0x00, 30), Stroke::new(1.0_f32, ACCENT_DEEP));
        }
        if let Some(d) = &self.drawing {
            if let Some(shape) = self.drawn_shape(d.start, d.end) {
                for c in shape.contours() {
                    let mut pts: Vec<Pos2> = c.pts.iter().map(|p| self.to_screen(*p)).collect();
                    if c.closed && !pts.is_empty() {
                        pts.push(pts[0]);
                    }
                    painter.extend(egui::Shape::dashed_line(&pts, Stroke::new(1.2_f32, Color32::from_rgb(0x20, 0x60, 0xd0)), 5.0, 3.0));
                }
                // the shape's own dimension lines, with the sizes so far
                self.decoration_preview(&painter, &shape);
            }
        }
        if !self.poly.is_empty() {
            let draw_col = Color32::from_rgb(0x20, 0x60, 0xd0);
            if self.tool == DrawTool::Spline && self.poly.len() >= 2 {
                let mut all_pts = self.poly.clone();
                if let Some(m) = resp.hover_pos() {
                    all_pts.push(self.to_mm(m));
                }
                let preview_spline = shape_edit::Spline::from_points(&all_pts, false);
                let eval = preview_spline.evaluate();
                let screen: Vec<Pos2> = eval.iter().map(|p| self.to_screen(*p)).collect();
                painter.add(egui::Shape::line(screen, Stroke::new(1.3_f32, draw_col)));
            } else {
                let mut pts: Vec<Pos2> = self.poly.iter().map(|p| self.to_screen(*p)).collect();
                if let Some(m) = resp.hover_pos() {
                    // show the live segment on its 45° step while Shift is held, matching the point
                    // the next click will place
                    let shift = ui.input(|i| i.modifiers.shift);
                    let end = match self.poly.last() {
                        Some(&last) if shift => self.to_screen(shape_edit::snap_angle(last, self.to_mm(m), LINE_ANGLE_STEP)),
                        _ => m,
                    };
                    pts.push(end);
                }
                painter.add(egui::Shape::line(pts, Stroke::new(1.3_f32, draw_col)));
            }
            for p in &self.poly {
                painter.circle_filled(self.to_screen(*p), 3.0, draw_col);
            }
        }
        // dimension lines, when switched on; then the typed values on the canvas: sizes of a new
        // shape, angle in rotate mode
        self.draw_dimensions(&painter);
        self.draw_distances(&painter, resp.hover_pos());
        self.draw_aligns(&painter);
        self.draw_on_lines(&painter);
        self.draw_fixes(&painter);
        self.draw_tangents(&painter);
        self.draw_text_fits(&painter);
        self.draw_offsets(&painter);
        self.draw_corners(&painter);
        self.draw_pattern_markers(&painter, resp.hover_pos());
        self.draw_circle_centers(&painter, resp.hover_pos());
        self.distance_edit_ui(ui.ctx(), &painter);
        self.offset_edit_ui(ui.ctx(), &painter);
        self.dims_ui(ui.ctx(), &painter);
        self.corner_edit_ui(ui.ctx(), &painter);
        self.angle_ui(ui.ctx(), &painter);
        // a tool cursor of our own over the drawing (hiding the system pointer)
        self.custom_cursor(ui.ctx(), &painter, rect, resp.hovered());
        // calibrate mode: crosshairs and measurement line
        self.calibrate_paint(&painter);
        // construction lines across the workpiece, below the rulers (only with the rulers shown)
        if self.sheet.is_shown("Lineale") {
            self.paint_guides(&painter);
        }
        // the worksheet over the design (rulers, axis cross…), with the pointer as it is now
        self.sheet.paint(sheet::Layer::Over, &self.sheet_view(rect), &painter);
        // construction-line numbers over the rulers; hover cursor on a handle, long press on the
        // number to edit it
        if self.sheet.is_shown("Lineale") {
            self.paint_guide_labels(&painter);
            self.guides_overlay(ui);
        }
        // last, so they lie over every label they belong to
        self.label_badges(ui);
    }

    /// The worksheet as its decorations see it.
    fn sheet_view(&self, canvas: Rect) -> sheet::SheetView {
        let datum = match self.doc.job.datum {
            Datum::LowerLeft => [0.0, 0.0],
            Datum::Center => [self.doc.job.width / 2.0, self.doc.job.height / 2.0],
        };
        sheet::SheetView { canvas, zoom: self.zoom, origin: self.origin, width: self.doc.job.width, height: self.doc.job.height, datum, pointer: self.mouse_mm, grid_lines: self.show_grid }
    }

    /// The shape a drawing tool makes from a drag between `a` and `b`.
    fn drawn_shape(&self, a: Pt, b: Pt) -> Option<Shape> {
        if (b[0] - a[0]).abs().max((b[1] - a[1]).abs()) < 0.5 {
            return None;
        }
        // each shape class decides how a drag makes it
        Some(match self.tool {
            DrawTool::Rect => RectShape::from_drag(a, b).into(),
            DrawTool::Ellipse => Ellipse::from_drag(a, b).into(),
            DrawTool::Circle => Circle::from_drag(a, b).into(),
            DrawTool::Arc => shape_edit::Arc::from_drag(a, b).into(),
            DrawTool::Polygon => Polygon::from_drag(a, b).into(),
            _ => return None,
        })
    }

    fn canvas_input(&mut self, resp: &Response, mouse: Option<Pt>) {
        // WHY: an open dialog is modal. The toolpath form alone takes plain clicks, each one a
        // shape in or out of the toolpath; nothing is drawn, moved or deleted behind any dialog
        if self.editor.is_some() {
            if resp.clicked() {
                if let Some(p) = mouse {
                    self.click_into_toolpath(p);
                }
            }
            return;
        }
        if dialogs::any_open(&resp.ctx) {
            return;
        }
        // construction lines: grabbed and moved only on the ruler, never in the drawing. A ruler
        // interaction takes precedence over everything else.
        if self.guide_ruler_interact(resp) {
            return;
        }
        // a pattern marker takes its clicks (double-click opens the dialog), before selection
        if self.circle_center_interact(resp) || self.pattern_marker_interact(resp) {
            return;
        }
        // the picking modes — dimension (D), level/upright (H), point on line (K) — take the clicks:
        // they pick points and lines, nothing is selected. Nothing moves while one is on either:
        // moving and resizing belong to the select tool (S), so a drag here does nothing at all
        if self.picking_mode() {
            // WHY: these modes snap nothing; a snap mark left from the tool before (a centre
            // caught while drawing or dragging) would stand there as a second point
            self.snap_mark = None;
            self.edit.last_snap = None;
            if self.edit.is_busy() {
                // a gesture begun before the mode came on is taken back, not finished in it
                self.edit.cancel(&mut self.doc.shapes);
                if self.gesture_undo {
                    self.history.take_back();
                    self.gesture_undo = false;
                }
            }
            let dragging = resp.drag_started_by(egui::PointerButton::Primary) || resp.dragged_by(egui::PointerButton::Primary) || resp.drag_stopped();
            if dragging {
                return;
            }
            if self.align_mode.is_some() {
                self.align_input(resp, mouse);
            } else if self.on_line_mode.is_some() {
                self.on_line_input(resp, mouse);
            } else if self.fix_mode.is_some() {
                self.fix_input(resp, mouse);
            } else if self.tangent_mode.is_some() {
                self.tangent_input(resp, mouse);
            } else if self.text_fit_pick.is_some() {
                self.text_fit_input(resp, mouse);
            } else if self.offset_mode() {
                self.offset_input(resp, mouse);
            } else {
                self.dimension_input(resp, mouse);
            }
            // a click that ended the mode (another tool chosen) goes on to that tool below
            if self.picking_mode() {
                return;
            }
        }
        // the calibrate-image mode takes clicks to pick two points
        if self.calibrate_mode.is_some() {
            self.calibrate_input(resp, mouse);
            if self.calibrate_mode.is_some() {
                return;
            }
        }
        let (additive, uniform, press_origin) = resp.ctx.input(|i| (i.modifiers.shift || i.modifiers.command, i.modifiers.shift, i.pointer.press_origin()));
        // where the button went down: egui only reports a drag once the pointer has moved a few
        // pixels, and by then it may already be off the handle
        let press = press_origin.map(|p| self.to_mm(p));
        let pointer = resp.interact_pointer_pos().or(resp.hover_pos()).map(|p| self.to_mm(p));
        let started = resp.drag_started_by(egui::PointerButton::Primary);
        let dragging = resp.dragged_by(egui::PointerButton::Primary);
        let view = self.view();
        let copy = resp.ctx.input(|i| i.modifiers.ctrl || i.modifiers.alt);
        self.update_snapping();
        // "Press SHIFT to disable snapping" while moving and drawing
        let shapes_tool = !matches!(self.tool, DrawTool::Select | DrawTool::NodeEdit | DrawTool::Polyline | DrawTool::Spline | DrawTool::Slot);
        if uniform && (shapes_tool || matches!(self.edit.gesture(), Some(Gesture::Move { .. }))) {
            self.edit.snapping.radius = 0.0;
        }
        self.snap_mark = None;
        match self.tool {
            DrawTool::Select | DrawTool::NodeEdit => {
                let tool = self.edit_tool();
                if self.tool == DrawTool::NodeEdit && resp.double_clicked() {
                    if let Some(m) = mouse {
                        self.node_double_click(m, view);
                    }
                } else if started {
                    if let Some(p) = press.or(pointer) {
                        // WHY before the press: the turn works on copies taken at the press, so a typed
                        // size must have become a binding by then (same undo step as the turn)
                        let on_knob = !self.edit.rotate_locked && self.edit.rotate_handle(&self.doc.shapes, view).is_some_and(|h| dist(h, p) <= view.tolerance);
                        if on_knob {
                            self.push_undo();
                            self.free_sizes_to_turn();
                        }
                        self.gesture_undo = self.edit.press(&self.doc.shapes, p, view, tool, additive).edits();
                        if self.gesture_undo && !on_knob {
                            self.push_undo();
                        }
                    }
                } else if resp.clicked() || resp.double_clicked() {
                    if let Some(p) = mouse {
                        let before = self.edit.selection.clone();
                        self.edit.press(&self.doc.shapes, p, view, tool, additive);
                        self.edit.release(&self.doc.shapes);
                        self.click_outline(p, view.tolerance, additive, &before);
                        // a click on a ghost child (frozen, so the editor ignored it) selects the
                        // pattern through its source
                        if self.edit.selection.is_empty() {
                            if let Some(src) = self.pattern_child_source_at(p, view) {
                                self.edit.selection = vec![src];
                            }
                        }
                        // a double-click on a shape opens its "Eigenschaften" panel (the same
                        // fields as the Transform tool); no conflict in Select mode, where a
                        // double-click otherwise only selects like a single click
                        if resp.double_clicked() && self.tool == DrawTool::Select && !self.edit.selection.is_empty() {
                            self.tool_form = Some(ToolForm::Transform);
                        }
                        self.polyline_status();
                    }
                }
                if dragging && self.edit.is_busy() {
                    if let Some(m) = pointer {
                        self.edit.drag(&mut self.doc.shapes, m, uniform);
                        // keep the ghost children following the source live, not only on drop
                        self.sync_patterns();
                    }
                }
                if resp.drag_stopped() && self.edit.is_busy() {
                    // "Hold CTRL to create copy": the originals stay, the moved shapes are new
                    let originals = match self.edit.gesture() {
                        // WHY: an image is never copied (see `make_clip`), so with Ctrl it is just moved
                        Some(Gesture::Move { orig, .. }) if copy => Some(orig.iter().filter(|o| !matches!(o.shape, Shape::RefImage(_))).cloned().collect::<Vec<_>>()).filter(|o| !o.is_empty()),
                        _ => None,
                    };
                    let outcome = self.edit.release(&self.doc.shapes);
                    // a frame drawn round shapes takes them whole
                    if outcome == Outcome::Selected {
                        self.parts.clear();
                    }
                    if let (Outcome::Moved, Some(orig)) = (outcome, originals) {
                        self.keep_originals(orig);
                        self.gesture_undo = false;
                        return;
                    }
                    if self.gesture_undo && !outcome.changed_shapes() {
                        self.history.take_back();
                    }
                    self.gesture_undo = false;
                    match outcome {
                        Outcome::Moved => {}
                        // a size tied to a variable can't be dragged (the editor leaves it alone),
                        // so a resize or grip drag never touches a binding
                        Outcome::Resized => {}
                        Outcome::NodeMoved => {
                            self.drop_bindings_of_selection();
                        }
                        Outcome::Rotated => {}
                        Outcome::Reshaped => {}
                        Outcome::Selected if self.edit.rotate_mode => {}
                        // a selection box round an open vector: say how its parts are edited now
                        Outcome::Selected => self.polyline_status(),
                        _ => {}
                    }
                    // a move that lands near a construction line snaps the selection onto it and
                    // attaches it (soft constraint). Only on an actual user move, not a copy.
                    if outcome == Outcome::Moved {
                        let sel = self.edit.selection.clone();
                        let off = self.guide_snap_offset(&sel);
                        if off != [0.0, 0.0] {
                            for id in &sel {
                                if let Some(item) = self.doc.shapes.iter_mut().find(|s| s.id == *id) {
                                    *item = item.translated(off[0], off[1]);
                                }
                            }
                        }
                    }
                    if outcome.changed_shapes() {
                        self.sync_patterns();
                        self.sync_image_from_shape();
                        self.recompute_all();
                    }
                }
            }
            DrawTool::Polyline | DrawTool::Spline | DrawTool::Slot => {
                // Shift keeps the new segment on 45° steps (0/45/90/…), as in PowerPoint, Keynote,
                // Sketch and Affinity; otherwise the point snaps to geometry/grid
                let mouse = mouse.map(|m| match self.poly.last() {
                    Some(&last) if uniform => shape_edit::snap_angle(last, m, LINE_ANGLE_STEP),
                    _ => self.snap(m),
                });
                if resp.double_clicked() {
                    self.finish_poly(false);
                } else if resp.clicked() {
                    if let Some(m) = mouse {
                        // a slot is an open centre-line: it never closes on its start, unlike a polyline
                        if self.tool != DrawTool::Slot && self.poly.len() >= 3 && dist(m, self.poly[0]) * self.zoom as f64 <= 8.0 {
                            self.finish_poly(true);
                        } else {
                            self.poly.push(m);
                        }
                    }
                }
            }
            t if t.is_vector_op() => self.vector_op_input(resp, mouse),
            t if t.is_object_op() => self.object_op_input(resp, mouse),
            DrawTool::Plugin => {
                let mouse = mouse.map(|m| self.snap(m));
                if let Some(m) = mouse.filter(|_| resp.clicked()) {
                    self.place_plugin(m);
                }
            }
            DrawTool::Text => {
                let mouse = mouse.map(|m| self.snap(m));
                if resp.clicked() {
                    if let Some(m) = mouse {
                        self.push_undo();
                        let id = self.add_shape(Text::new(m, t!("Text"), 20.0));
                        self.edit.selection = vec![id];
                        self.tool = DrawTool::Select;
                    }
                }
            }
            _ => {
                if started {
                    if let Some(p) = press.or(pointer) {
                        let p = self.snap(p);
                        self.drawing = Some(Drawing { start: p, end: p });
                    }
                } else if !dragging {
                    // show what the next press would snap to
                    if let Some(m) = mouse {
                        self.snap(m);
                    }
                }
                if dragging {
                    if let Some(m) = pointer {
                        let m = self.snap(m);
                        if let Some(d) = &mut self.drawing {
                            d.end = m;
                        }
                    }
                }
                if resp.drag_stopped() {
                    if let Some(d) = self.drawing.take() {
                        if let Some(shape) = self.drawn_shape(d.start, d.end) {
                            self.push_undo();
                            let id = self.add_shape(shape);
                            self.edit.selection = vec![id];
                            // type the exact size straight away
                            self.open_dims(id);
                        }
                    }
                }
            }
        }
    }

    fn finish_poly(&mut self, closed: bool) {
        let mut pts = std::mem::take(&mut self.poly);
        pts.dedup_by(|a, b| dist(*a, *b) < 1e-6);
        if pts.len() < 2 {
            return;
        }
        self.push_undo();
        let slot = self.tool == DrawTool::Slot;
        let id = if self.tool == DrawTool::Spline {
            self.add_shape(shape_edit::Spline::from_points(&pts, closed))
        } else if slot {
            self.add_shape(shape_edit::Slot::new(pts, shape_edit::SLOT_DEFAULT_RADIUS))
        } else {
            self.add_shape(Path::new(pts, closed))
        };
        self.edit.selection = vec![id];
        // a finished slot asks for its radius straight away, exactly like a circle after drawing
        if slot {
            self.open_dims(id);
        }
    }

    /// The outlines the toolpath under the pointer (in the list) cuts, drawn on the material's top,
    /// so the 3D preview can be checked against the drawing.
    fn paint_hovered_outlines(&self, painter: &egui::Painter, proj: &sim::Projection) {
        self.paint_hovered_outlines_by(painter, |p| proj.to_screen([p[0] as f32, p[1] as f32, 0.0]));
    }

    /// The outlines the toolpath under the pointer (in the list) cuts, in the 2D drawing too: which
    /// shapes belong to which toolpath shows at a glance.
    fn paint_hovered_outlines_2d(&self, painter: &egui::Painter) {
        self.paint_hovered_outlines_by(painter, |p| self.to_screen(p));
    }

    /// The hovered toolpath's outlines, each point put on screen by `to_screen`.
    fn paint_hovered_outlines_by(&self, painter: &egui::Painter, to_screen: impl Fn(Pt) -> Pos2) {
        let Some(tp) = self.tp_hovered.and_then(|i| self.doc.toolpaths.get(i)) else { return };
        let (contours, _) = tp.chosen_outlines(&self.doc.shapes);
        Self::paint_lit_contours(painter, contours, &to_screen, crate::theme::path_hover());
    }

    /// What the entry hovered in the problems window is about, lit up in the drawing in the colour
    /// of its severity: its shapes, the outlines its toolpaths cut, its distances and lines.
    fn paint_issue_subjects(&self, painter: &egui::Painter) {
        use cnc_core::issues::Subject;
        let Some(issue) = self.issue_hovered.and_then(|i| self.issues.get(i)) else { return };
        let tone = crate::widgets::issue_badge::colour(issue.severity);
        let to_screen = |p: Pt| self.to_screen(p);
        for subject in &issue.about {
            match subject {
                Subject::Shape(id) => {
                    if let Some(item) = self.doc.shapes.iter().find(|s| s.id == *id) {
                        Self::paint_lit_contours(painter, item.shape.contours(), &to_screen, tone);
                    }
                }
                Subject::Toolpath(i) => {
                    if let Some(tp) = self.doc.toolpaths.get(*i) {
                        Self::paint_lit_contours(painter, tp.chosen_outlines(&self.doc.shapes).0, &to_screen, tone);
                    }
                }
                Subject::Distance(i) => {
                    for (_, line) in self.distance_lines.iter().filter(|(n, _)| n == i) {
                        painter.line_segment(*line, Stroke::new(3.5_f32, crate::theme::path_hover_halo()));
                        painter.line_segment(*line, Stroke::new(1.8_f32, tone));
                    }
                }
                Subject::Guide(id) => {
                    if let Some(g) = self.doc.guides.iter().find(|g| g.id == *id) {
                        let r = self.canvas_rect;
                        let line = match g.axis {
                            cnc_core::guides::GuideAxis::Vertical => {
                                let x = self.to_screen([g.offset, 0.0]).x;
                                [Pos2::new(x, r.top()), Pos2::new(x, r.bottom())]
                            }
                            cnc_core::guides::GuideAxis::Horizontal => {
                                let y = self.to_screen([0.0, g.offset]).y;
                                [Pos2::new(r.left(), y), Pos2::new(r.right(), y)]
                            }
                        };
                        painter.line_segment(line, Stroke::new(2.0_f32, tone));
                    }
                }
                Subject::Variable(_) | Subject::ShapeSize(..) => {}
            }
        }
    }

    /// `contours` drawn lit up in `tone`, each point put on screen by `to_screen`.
    fn paint_lit_contours(painter: &egui::Painter, contours: Vec<shape_edit::Contour>, to_screen: &impl Fn(Pt) -> Pos2, tone: Color32) {
        for c in contours {
            let mut pts: Vec<Pos2> = c.pts.iter().map(|p| to_screen(*p)).collect();
            if c.closed {
                if let Some(&first) = pts.first() {
                    pts.push(first);
                }
            }
            // WHY: a dark halo under the line, so it stays readable on light and dark wood alike
            painter.add(egui::Shape::line(pts.clone(), Stroke::new(3.5_f32, crate::theme::path_hover_halo())));
            painter.add(egui::Shape::line(pts, Stroke::new(1.6_f32, tone)));
        }
    }

    fn view3d(&mut self, ui: &mut egui::Ui) {
        let (resp, painter) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
        let rect = resp.rect;
        self.canvas_rect = rect;
        // backdrop: soft vertical gradient
        let mut mesh = egui::Mesh::default();
        mesh.colored_vertex(rect.left_top(), Color32::from_rgb(0xf7, 0xf8, 0xfa));
        mesh.colored_vertex(rect.right_top(), Color32::from_rgb(0xf7, 0xf8, 0xfa));
        mesh.colored_vertex(rect.right_bottom(), Color32::from_rgb(0xc9, 0xce, 0xd6));
        mesh.colored_vertex(rect.left_bottom(), Color32::from_rgb(0xc9, 0xce, 0xd6));
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        painter.add(mesh);
        if resp.dragged_by(egui::PointerButton::Primary) {
            let d = resp.drag_delta();
            // like Fusion 360: the part follows the mouse (drag right turns the front to the right,
            // drag down tips the top towards the viewer)
            self.cam.yaw += d.x * 0.008;
            self.cam.pitch = (self.cam.pitch - d.y * 0.006).clamp(0.0, std::f32::consts::PI);
        }
        if resp.dragged_by(egui::PointerButton::Secondary) || resp.dragged_by(egui::PointerButton::Middle) {
            self.cam.pan += resp.drag_delta();
        }
        if resp.hovered() {
            let s = ui.input(|i| i.smooth_scroll_delta.y);
            self.cam.zoom = (self.cam.zoom * (s * 0.003).exp() * ui.input(|i| i.zoom_delta())).clamp(0.2, 20.0);
        }
        if self.sim.is_none() {
            self.sim = Some(Sim::new(HeightMap::for_preview(&self.doc.job, self.sim_quality), None));
        }
        if self.sim.as_ref().is_some_and(|s| s.anim.is_some()) {
            let dt = ui.input(|i| i.unstable_dt) as f64;
            self.step_animation(dt);
            ui.ctx().request_repaint();
        }
        // the G-code overlay: the machine's moves as the post-processor writes them (not while the
        // cutter is animated, which shows the cutting itself)
        let overlay = self.paths_in_3d && !self.sim.as_ref().is_some_and(|s| s.anim.is_some());
        if overlay {
            self.refresh_gcode_overlay();
        }
        if let Some(sim) = &self.sim {
            let proj = sim::Projection::new(rect, &self.doc.job, &self.cam);
            let layout = self.doc.job.width.to_bits() ^ self.doc.job.height.to_bits().rotate_left(21) ^ self.doc.job.thickness.to_bits().rotate_left(42);
            // a material no one knows (a project from another computer) shows as softwood
            let look_key = self.materials.get(&self.doc.job.material).map_or("", |m| m.look.as_str());
            self.gl3d.set_look(look_key, || crate::materials::look(look_key));
            self.gl3d.update(&sim.hm, &proj, layout);
            painter.add(self.gl3d.callback(rect, &proj));
            if overlay {
                self.paint_gcode_overlay(&painter, &proj);
            }
            self.paint_hovered_outlines(&painter, &proj);
        }
        painter.text(rect.left_bottom() + Vec2::new(12.0, -12.0), Align2::LEFT_BOTTOM, t!("Ziehen: drehen · Rechtsklick ziehen: verschieben · Scrollen: zoomen · Würfel: Ansicht wählen"), FontId::proportional(12.0), MUTED);
        // the decorations of the 3D view (the view cube: turn the view, pick a side, home, perspective)
        let proj = sim::Projection::new(rect, &self.doc.job, &self.cam);
        let visible = self.preview_indices();
        let cutter: Option<([f64; 3], &crate::tools::Tool)> = self.sim.as_ref().and_then(|s| {
            let pos = s.pos?;
            let (k, _) = s.anim?;
            let ti = *visible.get(k)?;
            Some((pos, &self.doc.toolpaths[ti].tool))
        });
        let mut view = crate::decorations::view3d::View3dContext { area: rect, cam: &mut self.cam, proj: &proj, zero: crate::decorations::view3d::zero_point(&self.doc.job), arrow_length: crate::decorations::view3d::arrow_length(&self.doc.job), cutter, thickness: self.doc.job.thickness as f32, renderer: &self.gl3d };
        self.view_decos.show(ui, &mut view);
        if let Some((k, _)) = self.sim.as_ref().and_then(|s| s.anim) {
            painter.text(rect.left_top() + Vec2::new(12.0, 12.0), Align2::LEFT_TOP, t!("Fräse Werkzeugweg %{n} …", n = k + 1), FontId::proportional(14.0), INK);
        }
    }

    fn keys(&mut self, ctx: &egui::Context) {
        // an open dialog takes every key: Delete, ⌘Z or the arrows must not change the drawing
        // behind it (egui has no modal windows, see dialogs::any_open)
        // WHY the scan window too where it is shown inside this one: its keys come here as well,
        // and ⌘Z there undoes in its own outline, not in the drawing
        if ctx.wants_keyboard_input() || dialogs::any_open(ctx) || self.scan.as_ref().is_some_and(|s| s.embedded()) {
            return;
        }
        let nudge = ctx.input(|i| {
            let step = nudge_step(i.modifiers);
            let mut d = [0.0, 0.0];
            for (key, dx, dy) in [(egui::Key::ArrowLeft, -1.0, 0.0), (egui::Key::ArrowRight, 1.0, 0.0), (egui::Key::ArrowUp, 0.0, 1.0), (egui::Key::ArrowDown, 0.0, -1.0)] {
                if i.key_pressed(key) {
                    d = [d[0] + dx * step, d[1] + dy * step];
                }
            }
            d
        });
        // the arrow keys move things only outside the picking modes (D, H, K): there nothing moves
        if nudge != [0.0, 0.0] && !self.picking_mode() {
            let before = self.snapshot();
            let tool = self.edit_tool();
            if self.edit.nudge(&mut self.doc.shapes, tool, nudge[0], nudge[1]) {
                // nudging a pattern source (or a node of it) carries the children along
                if self.sync_patterns() {
                    self.recompute_all();
                }
                self.push_undo_from(before);
            }
        }
        for action in ctx.input(shortcuts::pressed) {
            // a Space that moved the view (held while dragging) ends no line when let go
            if action == Action::NextLine && self.space_panned {
                continue;
            }
            self.run(action);
        }
        if ctx.input(|i| !i.key_down(egui::Key::Space)) {
            self.space_panned = false;
        }
    }

    /// Zoom by `factor` about the middle of the view (+ and - keys): the drawing in 2D, the camera in 3D.
    fn zoom_step(&mut self, factor: f32) {
        match self.mode {
            ViewMode::TwoD => self.zoom_about(self.canvas_rect.center(), factor),
            ViewMode::ThreeD => self.cam.zoom = (self.cam.zoom * factor).clamp(0.2, 20.0),
        }
    }

    /// Do what a shortcut (or its menu entry) stands for.
    fn run(&mut self, action: Action) {
        match action {
            Action::NodeEdit => self.toggle_node_edit(),
            Action::Cancel => self.cancel(),
            Action::Apply if !self.poly.is_empty() => self.finish_poly(false),
            Action::ClosePolyline if self.poly.len() >= 3 => self.finish_poly(true),
            Action::NextLine if !self.poly.is_empty() => {
                // the tool stays on, so the next click starts a new line
                self.finish_poly(false);
            }
            // Enter with one shape chosen: its sizes can be typed (with variables)
            Action::Apply if self.dims.is_none() && self.edit.selection.len() == 1 && self.tool == DrawTool::Select => self.open_selected_dims(),
            Action::Apply | Action::ClosePolyline | Action::NextLine => {}
            Action::Delete if self.delete_selected_constraint() => {}
            Action::Delete => {
                let before = self.snapshot();
                // a node picked in node mode, or on a selected open vector (as in Fusion 360: the
                // picked point goes, not the whole line)
                let polyline = self.tool == DrawTool::Select && self.edit.style(&self.doc.shapes) == shape_edit::SelectionStyle::Polyline;
                if (self.tool == DrawTool::NodeEdit || polyline) && self.edit.active_node.is_some() {
                    if self.edit.delete_active_node(&mut self.doc.shapes) {
                        // a deleted node on a pattern source must reach the children too
                        self.sync_patterns();
                        self.push_undo_from(before);
                        self.recompute_all();
                    } else if polyline {
                        // a line can't lose one of its two ends: the whole line goes
                        self.delete_selection();
                    }
                } else {
                    self.delete_selection();
                }
            }
            Action::Undo => self.do_undo(),
            Action::Redo => self.do_redo(),
            Action::SelectAll => {
                self.parts.clear();
                self.edit.selection = self.doc.shapes.iter().filter(|s| !s.hidden && !s.frozen).map(|s| s.id).collect();
            }
            Action::Group => self.group_selection(),
            Action::Ungroup => self.ungroup_selection(),
            Action::Duplicate => self.duplicate(),
            Action::Copy => self.copy_selection(),
            Action::Cut => {
                self.copy_selection();
                self.delete_selection();
            }
            Action::Paste => self.paste(),
            Action::New => self.guarded(None, Pending::NewJob),
            Action::Open => self.guarded(None, Pending::Open),
            Action::Save => self.save_project(false, |_| {}),
            Action::SaveAs => self.save_project(true, |_| {}),
            Action::View2D => self.mode = ViewMode::TwoD,
            Action::View3D => self.mode = ViewMode::ThreeD,
            Action::FitView => {
                self.fitted = false;
                self.cam = Camera { perspective: self.cam.perspective, ..Camera::default() };
            }
            Action::ZoomIn => self.zoom_step(ZOOM_STEP),
            Action::ZoomOut => self.zoom_step(1.0 / ZOOM_STEP),
            Action::ZoomSelection => self.zoom_to_selection(),
            // WHY a key only goes in: pressed again it stays (as a tool key does); S or Esc leave
            Action::Dimension if self.dim_mode.is_none() => self.toggle_dim_mode(),
            Action::Align if self.align_mode.is_none() => self.toggle_align_mode(),
            Action::OnLine if self.on_line_mode.is_none() => self.toggle_on_line_mode(),
            Action::Tangent if self.tangent_mode.is_none() => self.toggle_tangent_mode(),
            Action::Dimension | Action::Align | Action::OnLine | Action::Tangent => {}
            Action::Select => self.pick_tool(DrawTool::Select),
            Action::Line => self.pick_tool(DrawTool::Polyline),
            Action::SplineTool => self.pick_tool(DrawTool::Spline),
            Action::Rectangle => self.pick_tool(DrawTool::Rect),
            Action::Circle => self.pick_tool(DrawTool::Circle),
            Action::Offset => self.column_click(Icon::Offset),
            Action::Trim => self.pick_tool(DrawTool::Trim),
            Action::Shortcuts => self.shortcuts_open = !self.shortcuts_open,
        }
    }

    /// A tool chosen by its key: the same as clicking it in the tool column.
    fn pick_tool(&mut self, tool: DrawTool) {
        // a draw/select tool and a constraint mode are mutually exclusive (XOR): choosing a tool
        // leaves every picking mode and drops any chosen-constraint decoration
        self.dim_mode = None;
        self.align_mode = None;
        self.on_line_mode = None;
        self.fix_mode = None;
        self.tangent_mode = None;
        self.text_fit_pick = None;
        self.distance_edit = None;
        self.selected_constraint = None;
        self.column_click(Icon::Draw(tool));
    }

    /// N: the selected vector into node editing (a drawn shape becomes a plain vector), and back
    /// to selecting.
    fn toggle_node_edit(&mut self) {
        if self.tool == DrawTool::NodeEdit {
            self.tool = DrawTool::Select;
            return;
        }
        if self.edit.selection.is_empty() {
            return;
        }
        let shapes_only = self.doc.shapes.iter().any(|s| self.edit.selection.contains(&s.id) && s.nodes().is_none());
        if shapes_only {
            self.to_curves();
        }
        self.dims = None;
        self.edit.rotate_mode = false;
        self.tool = DrawTool::NodeEdit;
    }

    /// Esc: stop a drag (putting the shapes back), else leave the rotate mode, else drop a line
    /// being drawn, else go back to selecting, else clear the selection.
    fn cancel(&mut self) {
        if self.selected_constraint.take().is_some() {
            return;
        }
        if self.cancel_align_mode() {
            return;
        }
        if self.cancel_on_line_mode() {
            return;
        }
        if self.cancel_fix_mode() {
            return;
        }
        if self.cancel_tangent_mode() {
            return;
        }
        if self.cancel_text_fit_pick() {
            return;
        }
        if self.cancel_offset_mode() {
            return;
        }
        if self.cancel_dim_mode() {
            return;
        }
        if self.cancel_calibrate() {
            return;
        }
        if self.edit.is_busy() {
            self.edit.cancel(&mut self.doc.shapes);
            if self.gesture_undo {
                self.history.take_back();
                self.gesture_undo = false;
            }
        } else if self.edit.rotate_mode {
            self.edit.rotate_mode = false;
        } else if !self.poly.is_empty() || self.drawing.is_some() {
            self.poly.clear();
            self.drawing = None;
        } else if self.tool != DrawTool::Select {
            self.tool = DrawTool::Select;
        } else {
            self.edit.selection.clear();
        }
    }

    fn save_thumbnail(&mut self, ctx: &egui::Context) {
        if self.thumb_pending == 0 || self.shot.is_some() {
            return;
        }
        let now = ctx.input(|i| i.time);
        if self.thumb_pending != 1 && now - self.thumb_started > 3.0 {
            // no picture came: give up, and let whatever waited for it go on
            self.thumb_pending = 0;
            if let Some(mode) = self.thumb_restore_mode.take() {
                self.mode = mode;
            }
            self.paths_in_3d = self.thumb_restore_bands;
            return;
        }
        if self.thumb_pending == 1 {
            self.thumb_started = now;
            // the thumbnail is the plain 2D drawing: switch to 2D and turn the G-code bands off (a
            // 3D simulation would carve the whole V-carve through the height map, which takes
            // seconds and froze "save"). The old mode and band switch are restored below.
            self.thumb_restore_mode = Some(self.mode);
            self.thumb_restore_bands = self.paths_in_3d;
            self.mode = ViewMode::TwoD;
            self.paths_in_3d = false;
            self.thumb_pending = 2;
            ctx.request_repaint();
            return;
        }
        if self.thumb_pending == 2 {
            // Wait one frame for the 3D view to render
            self.thumb_pending = 3;
            ctx.request_repaint();
            return;
        }
        if self.thumb_pending == 3 {
            self.thumb_pending = 4;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
            ctx.request_repaint();
            return;
        }
        let image = ctx.input(|i| {
            i.raw.events.iter().find_map(|e| match e {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(img) = image {
            self.thumb_pending = 0;
            // Restore the original view mode and the G-code band switch
            if let Some(mode) = self.thumb_restore_mode.take() {
                self.mode = mode;
            }
            self.paths_in_3d = self.thumb_restore_bands;
            let Some(path) = &self.path else { return };
            let thumb = thumb_path(path);
            let [w, h] = img.size;
            let bytes: Vec<u8> = img.pixels.iter().flat_map(|c| c.to_array()).collect();
            if let Some(full) = image::RgbaImage::from_raw(w as u32, h as u32, bytes) {
                let ppp = ctx.pixels_per_point();
                let r = self.canvas_rect;
                let x = (r.left() * ppp).round() as u32;
                let y = (r.top() * ppp).round() as u32;
                let cw = ((r.width() * ppp).round() as u32).min(w as u32 - x);
                let ch = ((r.height() * ppp).round() as u32).min(h as u32 - y);
                let cropped = image::imageops::crop_imm(&full, x, y, cw, ch).to_image();
                let tw = 320u32;
                let th = (tw as f32 * ch as f32 / cw as f32).round().max(1.0) as u32;
                let small = image::imageops::resize(&cropped, tw, th, image::imageops::FilterType::Triangle);
                let _ = small.save(&thumb);
            }
        }
    }

    /// Capture the window into the video recording, if one is running: request a screenshot when a
    /// video frame is due and feed the arriving picture to the recorder. Runs every frame, after the
    /// window is drawn, so the picture holds the virtual cursor, its status panel and any caption.
    /// Skipped while a PNG screenshot is pending, so the two never fight over the screenshot event.
    fn pump_recording(&mut self, ctx: &egui::Context) {
        if self.recorder.is_none() || self.shot.is_some() {
            return;
        }
        let now = ctx.input(|i| i.time);
        match self.recording_area {
            // the window: egui's own screenshot of the viewport, asked for on an earlier frame
            crate::recording::RecordingArea::Window => {
                let image = ctx.input(|i| i.raw.events.iter().find_map(|e| match e {
                    egui::Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                }));
                if let (Some(img), Some(rec)) = (image, self.recorder.as_mut()) {
                    rec.frame(img, now);
                }
            }
            // the whole screen: grabbed straight from the display when a frame is due, the avatar laid
            // on top so it stays over everything (a dialog or browser over the window can't hide it)
            crate::recording::RecordingArea::Screen => {
                if self.recorder.as_ref().is_some_and(|r| r.wants_frame(now)) {
                    match self.capture_screen_frame(ctx) {
                        Ok(frame) => {
                            if let Some(rec) = self.recorder.as_mut() {
                                rec.frame(std::sync::Arc::new(frame), now);
                            }
                        }
                        Err(why) => {
                            self.recording_failed = Some(why);
                            self.recorder = None;
                            self.desktop_icons = None;
                            return;
                        }
                    }
                }
            }
        }
        // the encoder gave up: stop at once and say why, instead of recording into nothing until
        // the script's recording_stop (which then reports this reason)
        if self.recorder.as_ref().is_some_and(|r| r.failed()) {
            let why = self.recorder.take().map_or_else(|| "the recording stopped".to_string(), |r| r.stop().err().unwrap_or_else(|| "the recording stopped".into()));
            self.recording_failed = Some(why);
            self.desktop_icons = None;
            return;
        }
        // the window needs a fresh screenshot asked for when the next frame is due; the screen is
        // grabbed above, so only the window path asks here
        if matches!(self.recording_area, crate::recording::RecordingArea::Window) && self.recorder.as_ref().is_some_and(|r| r.wants_frame(now)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
        }
        ctx.request_repaint();
    }

    /// One frame of the whole-screen recording: the display's visible area grabbed from CoreGraphics,
    /// with the live avatar laid on top at the same spot it shows in the window (so it is never hidden
    /// by a dialog or browser). The avatar's position is worked out in screen points and turned into
    /// the grabbed picture's pixels with the capture's own origin and scale.
    /// The screen area a whole-screen recording captures, in top-left points: the main screen's
    /// visible area, with the teleprompter's docked strip cut off (it is its own window beside the
    /// main one and must not be in the video). Used for the grab and for placing the avatar, so the
    /// preview window and the composited avatar land in the same corner.
    fn screen_capture_region(&self, ctx: &egui::Context) -> Result<(f64, f64, f64, f64), String> {
        let (x, y, w, h) = crate::recording::screen::visible_frame()?;
        Ok(match self.script_open.then(|| ctx.input_for(egui::ViewportId::from_hash_of("script_window"), |i| i.viewport().outer_rect)).flatten() {
            Some(tp) => crate::recording::screen::without_teleprompter((x, y, w, h), (tp.min.x as f64, tp.max.x as f64)),
            None => (x, y, w, h),
        })
    }

    fn capture_screen_frame(&self, ctx: &egui::Context) -> Result<egui::ColorImage, String> {
        let (x, y, w, h) = self.screen_capture_region(ctx)?;
        // the avatar is drawn as the in-window overlay (see draw_avatar), so the screen grab already
        // films it where the window is — no separate compositing needed
        crate::recording::screen::capture_region(x, y, w, h)
    }


    fn screenshot(&mut self, ctx: &egui::Context) {
        let Some((_, frames, _)) = &mut self.shot else { return };
        *frames += 1;
        let frame = *frames;
        ctx.request_repaint();
        // a toast just before the picture, to review its look
        if frame == 100 && std::env::var("CNCCRAFT_SHOW_TOAST").is_ok() {
            crate::widgets::toast::post(ctx, t!("Hilfslinien gesperrt: Sie können nicht mehr verschoben, bearbeitet oder gelöscht werden. Formen rasten weiter an ihnen ein."));
        }
        // the value field of a construction line open, as after a long press on its number
        if frame == 90 {
            // the number of the line, counted from 1
            let nth = std::env::var("CNCCRAFT_GUIDE_EDIT").ok().and_then(|v| v.parse::<usize>().ok());
            if let Some(id) = nth.and_then(|n| self.doc.guides.get(n.checked_sub(1)?)).map(|g| g.id) {
                self.open_guide_edit(id);
            }
        }
        let Some((path, _, close_after)) = &self.shot else { return };
        let close_after = *close_after;
        // wait past frame 110 until the recalculation service has finished, so the picture shows
        // the toolpath bands and not a half-built frame (but never hang: cap the wait)
        if frame >= 110 && self.recalc.busy() && frame < 600 {
            return;
        }
        if frame == 110 || (frame > 110 && !self.recalc.busy()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
        }
        let image = ctx.input(|i| {
            i.raw.events.iter().find_map(|e| match e {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(img) = image {
            let [w, h] = img.size;
            let bytes: Vec<u8> = img.pixels.iter().flat_map(|c| c.to_array()).collect();
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            match image::save_buffer(path, &bytes, w as u32, h as u32, image::ExtendedColorType::Rgba8) {
                Ok(()) => eprintln!("Bild gespeichert: {}", path.display()),
                Err(e) => eprintln!("Bild konnte nicht gespeichert werden: {e}"),
            }
            self.shot = None;
            // the command-line screenshot mode quits when done; a script's screenshot leaves the app open
            if close_after {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
        if frame > 400 {
            eprintln!("Kein Bild erhalten");
            self.shot = None;
            if close_after {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}

impl eframe::App for App {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        storage.set_string("cnccraft_theme", self.theme_choice.key().to_string());
        // WHY only a language picked: one taken from the system follows the system at the next start
        if self.lang_chosen {
            storage.set_string("cnccraft_lang", self.lang.code().to_string());
        }
        storage.set_string("cnccraft_post_idx", self.post_idx.to_string());
        storage.set_string("cnccraft_gcode_in_3d", self.paths_in_3d.to_string());
        // the script survives a restart, so a demo being written is not lost
        storage.set_string("cnccraft_script", self.script_text.clone());
        let paths: Vec<String> = self.recent_files.iter().map(|p| p.to_string_lossy().into_owned()).collect();
        if let Ok(json) = serde_json::to_string(&paths) {
            storage.set_string("cnccraft_recent", json);
        }
        storage.set_string("cnccraft_tools_open", self.tools_open.to_string());
        storage.set_string("cnccraft_snap_to_geometry", self.snap_to_geometry.to_string());
        storage.set_string("cnccraft_snap_to_center", self.snap_to_center.to_string());
        storage.set_string("cnccraft_snap_to_gap", self.snap_to_gap.to_string());
        storage.set_string("cnccraft_grid_snap", self.snap_grid.to_string());
        storage.set_string("cnccraft_grid_shown", self.show_grid.to_string());
        storage.set_string("cnccraft_grid_spacing", self.grid_spacing.to_string());
        storage.set_string("cnccraft_snap_radius", self.snap_radius_px.to_string());
        storage.set_string("cnccraft_show_dims", self.show_dims.to_string());
        storage.set_string("cnccraft_paths_open", self.paths_open.to_string());
        storage.set_string("cnccraft_sim_rate", self.sim_rate.to_string());
        storage.set_string("cnccraft_sim_quality", self.sim_quality.to_string());
        storage.set_string("cnccraft_preview_scope", format!("{:?}", self.preview_scope));
        storage.set_string("cnccraft_output_scope", format!("{:?}", self.output_scope));
        storage.set_string("cnccraft_export_per_tool", self.export_per_tool.to_string());
        storage.set_string("cnccraft_scan_cameras", self.camera_choices.to_json());
        storage.set_string("cnccraft_update_on_start", self.update_on_start.to_string());
        storage.set_string("cnccraft_cam_perspective", self.cam.perspective.to_string());
        storage.set_string("cnccraft_layer_type", (if self.last_layer_image { "image" } else { "vector" }).into());
        storage.set_string("cnccraft_tools", self.lib.to_json());
        storage.set_string("cnccraft_materials", self.materials.to_json());
        if let Some(json) = self.last_job.as_ref().and_then(|j| serde_json::to_string(j).ok()) {
            storage.set_string("cnccraft_last_job", json);
        }
    }

    /// The program ends as asked: the copy of the unsaved work goes, unless the changes are still
    /// there (they were neither saved nor given up), then it stays for the next start.
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        let keep = self.is_dirty();
        if keep {
            self.keep_aside();
        }
        if let Some(keeper) = self.keeper.take() {
            keeper.end(keep);
        }
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        // WHY: the file window runs on a thread of its own (see `file_ask`), so it can't block the
        // frame loop; it blocks the user instead: while it is open no click or key reaches the app,
        // so nothing it answers for (e.g. the toolpaths being exported) can change underneath it
        if self.file_ask.is_some() {
            raw_input.events.retain(|e| matches!(e, egui::Event::WindowFocused(_)));
            raw_input.dropped_files.clear();
            raw_input.hovered_files.clear();
        }
        self.selftest_input(raw_input);
        let mut hand = false;
        if raw_input.viewport_id == egui::ViewportId::ROOT {
            // the presenter's awaited key or click releases the script and goes no further
            if self.presenter.filter_input(raw_input) {
                ctx.request_repaint();
            }
            // while the script waits, the presenter's hand drives and the cursor follows it;
            // otherwise a playing script has the window to itself
            hand = self.route_input(ctx, raw_input);
        }
        if !hand {
            self.demo.feed(raw_input);
        }
        self.take_tabs(raw_input);
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.egui_ctx = Some(ctx.clone());
        // every length shown or typed this frame is in the document's unit
        shape_edit::units::set(self.doc.unit());
        dialogs::begin_frame(ctx);
        self.answer_file_ask(ctx);
        self.sync_theme(ctx);
        // carry out the commands a script sent since the last frame, and keep the frames coming
        // while the virtual cursor is still playing a demo
        self.pump_commands(ctx);
        self.drive_menu(ctx);
        self.drive_agent_script(ctx);
        self.drive_script(ctx);
        self.drive_presenter();
        if self.demo.busy() || self.demo.animating() {
            ctx.request_repaint();
        }
        // after a short rest with nothing playing, the virtual cursor hides itself (about 1.5 s at
        // 60 fps); any new script step turns it back on
        if self.demo.on {
            let active = self.demo.busy() || self.menu_drive_busy() || self.script_busy() || self.script_playing() || self.presenter.hand;
            if active {
                self.cursor_idle = 0;
            } else {
                self.cursor_idle += 1;
                if self.cursor_idle >= 90 {
                    self.demo.on = false;
                    self.cursor_idle = 0;
                } else {
                    ctx.request_repaint_after(std::time::Duration::from_millis(16));
                }
            }
        }
        // pick up a finished update check and repaint the window showing it, if one is open
        if self.update.poll() && (self.about || self.update_dialog) {
            ctx.request_repaint();
        }
        // a layer was switched on or off: what is on it joins or leaves the picking and the cutting.
        // Pattern children are frozen too (passive ghosts of their source), in the same pass so the
        // flag stays stable frame to frame and does not trigger an endless recompute.
        let children = self.pattern_child_ids();
        if self.doc.layers.sync_with(&mut self.doc.shapes, |id| children.contains(&id)) {
            self.edit.retain_existing(&self.doc.shapes);
            self.recompute_all();
        }
        self.edit.priority_layer = self.doc.layers.active;
        if self.selftest.is_some() {
            // the synthetic events come one per frame, so keep the frames coming
            ctx.request_repaint();
        }
        // closing the window (or quitting) with unsaved changes asks first: about the plugins, then
        // about the drawing
        let closing = ctx.input(|i| i.viewport().close_requested()) && self.shot.is_none() && self.selftest.is_none();
        if closing && self.plugins_hold_quit() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        } else if ctx.input(|i| i.viewport().close_requested()) && self.shot.is_none() && self.selftest.is_none() && self.is_dirty() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.unsaved = Some(Pending::Close);
        }
        // the title bar shows whether there are unsaved changes (looked at twice a second)
        let now = ctx.input(|i| i.time);
        if now - self.dirty_checked > 0.5 {
            self.refresh_dirty(now);
        }
        self.autosave(now);
        // "Quit" from the Dock (or ⌘Q) was held back by the system because of unsaved changes
        if crate::quit::take_request() && self.shot.is_none() && self.selftest.is_none() {
            if self.plugins_hold_quit() {
                // asked about first
            } else if self.is_dirty() {
                self.unsaved = Some(Pending::Close);
            } else {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(500));
        self.keys(ctx);
        self.commit_field_edit(ctx);
        // the rotate session lasts as long as the same selection stays in the rotate mode
        self.edit.settle_turning();
        self.edit.rotate_locked = self.doc.cons.pins_angle(&self.doc.shapes, &self.edit.selection);
        // a window that wants an answer first: nothing is left half typed above it
        if self.modal_open() {
            self.abort_inputs();
        }
        self.refresh_vars();
        self.apply_constraints();
        // the newest finished recalculation (moves and bands), if one came back since the last frame
        self.take_recalc_outcome();
        self.issues = self.doc.issues();
        if self.rebase {
            self.rebase = false;
            self.saved_text = self.project_text();
        }
        // the arrangement of the window: see the layout module
        self.title_bar(ctx);
        self.layer_window(ctx);
        if !self.start_page {
            self.status_bar(ctx);
            self.tool_column(ctx);
            self.tool_form_panel(ctx);
            // the list sets it again while the pointer is over one of its rows
            self.tp_hovered = None;
            self.toolpath_panel(ctx);
        }
        // a tooltip with an icon and one without, held on screen to review their look
        if self.shot.is_some() && std::env::var("CNCCRAFT_SHOW_TIP").is_ok() {
            let tips = [
                (Pos2::new(320.0, 110.0), Tip::new(t!("Tasche"), t!("Räumt die Fläche innerhalb geschlossener Vektoren bis zur Zieltiefe aus: als Ringe von innen nach außen, hin und her im Raster oder als eine durchgehende Spirale. Flächen innerhalb der Tasche bleiben als Inseln stehen.")).icon(Icon::Pocket).big(), false),
                (Pos2::new(320.0, 260.0), layout::tool_tip(Icon::Union), true),
                (Pos2::new(320.0, 380.0), Tip::new(t!("Zustellung"), t!("So tief schneidet der Fräser je Durchgang. Die Zieltiefe wird in gleich große Durchgänge geteilt.")), false),
            ];
            for (i, (at, tip, disabled)) in tips.iter().enumerate() {
                egui::Area::new(egui::Id::new(("review_tip", i))).order(egui::Order::Tooltip).fixed_pos(*at).show(ctx, |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| if *disabled { tip.show_disabled(ui) } else { tip.show(ui) });
                });
            }
        }
        egui::CentralPanel::default().frame(egui::Frame::none()).show(ctx, |ui| {
            if self.start_page {
                self.start_page_ui(ui);
                return;
            }
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            self.canvas_toolbar(ui);
            if self.mode == ViewMode::TwoD {
                self.canvas(ui);
            } else {
                self.view3d(ui);
            }
        });
        if !self.start_page {
            self.sheet_interact(ctx);
        }
        self.job_dialog_ui(ctx);
        self.variables_dialog(ctx);
        self.new_variable_dialog(ctx);
        self.export_dialog_ui(ctx);
        self.export_file_ui(ctx);
        self.unsaved_ui(ctx);
        self.recovery_ui(ctx);
        self.about_ui(ctx);
        self.update_ui(ctx);
        self.script_ui(ctx);
        self.plugin_window_ui(ctx);
        self.command_help_ui(ctx);
        if self.shortcuts_open {
            dialogs::shortcuts::window(ctx, &mut self.shortcuts_open);
        }
        self.import_missing_ui(ctx);
        self.dxf_import_ui(ctx);
        self.plugins_missing_ui(ctx);
        self.open_failed_ui(ctx);
        self.paste_refused_ui(ctx);
        self.problems_ui(ctx);
        self.pp_dialog_ui(ctx);
        self.tool_dialog_ui(ctx);
        self.material_dialog_ui(ctx);
        self.calibrate_dialog(ctx);
        self.scan_window_ui(ctx);
        self.save_thumbnail(ctx);
        if self.thumb_pending == 0 {
            if let Some(what) = self.after_thumb.take() {
                self.run_pending(Some(ctx), what);
            }
        }
        crate::widgets::toast::show(ctx);
        // the caption first, then the virtual cursor, then the presenter's avatar over everything —
        // the cursor included (the cursor and the avatar share the top layer, painted in this order)
        self.draw_text_overlay(ctx);
        self.demo.draw(ctx, self.canvas_rect);
        self.hand_pointer(ctx);
        self.draw_avatar(ctx);
        // the listener on the document: whatever this frame changed (a command done, undone or redone,
        // or a change derived from one) becomes ONE event for the recalculation service
        self.publish_document_changes();
        // a drawing step is often recorded when the button goes down but made when it comes up, so
        // a release, a key or typed text is a reason to look again too
        let acted = ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::PointerButton { pressed: false, .. } | egui::Event::Key { pressed: true, .. } | egui::Event::Text(_) | egui::Event::Paste(_))));
        self.notice_changes(ctx.input(|i| i.time), acted);
        self.pump_recording(ctx);
        self.screenshot(ctx);
    }
}

// ---------------- helpers ----------------

/// The one layer on top of everything in the main window, shared by what must lie over all else in a
/// recording: the virtual cursor, then the presenter's avatar over it. One layer, because egui paints
/// separate layers of the same order in no fixed order — these two would swap places from frame to
/// frame. Within the layer, what is painted later lies on top.
pub(crate) fn top_overlay_layer() -> egui::LayerId {
    egui::LayerId::new(egui::Order::Debug, egui::Id::new("cnccraft_top_overlay"))
}

/// Map a script's key name to an `egui::Key` (named keys, or a single letter/digit).
pub(crate) fn parse_key(name: &str) -> Option<egui::Key> {
    use egui::Key;
    Some(match name.to_ascii_lowercase().as_str() {
        "enter" | "return" => Key::Enter,
        "escape" | "esc" => Key::Escape,
        "tab" => Key::Tab,
        "space" => Key::Space,
        "delete" | "del" => Key::Delete,
        "backspace" => Key::Backspace,
        "up" => Key::ArrowUp,
        "down" => Key::ArrowDown,
        "left" => Key::ArrowLeft,
        "right" => Key::ArrowRight,
        s if s.len() == 1 => egui::Key::from_name(&s.to_ascii_uppercase())?,
        _ => return None,
    })
}

fn thumb_path(project: &std::path::Path) -> PathBuf {
    let mut p = project.as_os_str().to_owned();
    p.push(".thumb.png");
    PathBuf::from(p)
}

/// A two-option segmented toggle (like the in/mm switch), primary side filled.
fn segmented<T: PartialEq + Copy>(ui: &mut egui::Ui, value: &mut T, options: [(T, String); 2]) -> bool {
    let mut changed = false;
    egui::Frame::none().fill(separator()).rounding(4.0).inner_margin(2.0).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (opt, label) in options {
                let on = *value == opt;
                let b = egui::Button::new(egui::RichText::new(label).color(if on { Color32::WHITE } else { ink() }))
                    .fill(if on { PRIMARY } else { Color32::TRANSPARENT })
                    .rounding(4.0)
                    .min_size(Vec2::new(58.0, 22.0));
                if ui.add(b).clicked() && !on {
                    *value = opt;
                    changed = true;
                }
            }
        });
    });
    changed
}

/// A small 3D block sketch with X/Y/Z marks, like the job illustration.
fn block_sketch(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(72.0, 60.0), Sense::hover());
    let p = ui.painter();
    let o = rect.left_top() + Vec2::new(8.0, 20.0);
    let w = 38.0;
    let h = 24.0;
    let d = Vec2::new(16.0, -11.0); // depth offset
    let fl = [o, o + Vec2::new(w, 0.0), o + Vec2::new(w, h), o + Vec2::new(0.0, h)];
    let top = [fl[0] + d, fl[1] + d, o + Vec2::new(w, 0.0), o];
    let wood = Color32::from_rgb(0xd8, 0xb8, 0x88);
    let line = Stroke::new(1.3_f32, Color32::from_gray(90));
    // top face
    p.add(egui::Shape::convex_polygon(vec![o, o + Vec2::new(w, 0.0), o + Vec2::new(w, 0.0) + d, o + d], wood.gamma_multiply(1.1), line));
    // right face
    p.add(egui::Shape::convex_polygon(vec![o + Vec2::new(w, 0.0), o + Vec2::new(w, h), o + Vec2::new(w, h) + d, o + Vec2::new(w, 0.0) + d], wood.gamma_multiply(0.82), line));
    // front face
    p.add(egui::Shape::convex_polygon(fl.to_vec(), wood, line));
    let _ = top;
    // axis hints
    p.text(o + Vec2::new(w / 2.0, h + 7.0), Align2::CENTER_CENTER, "X", FontId::proportional(9.0), muted());
    p.text(o + Vec2::new(w + d.x / 2.0 + 6.0, h / 2.0 + d.y / 2.0), Align2::CENTER_CENTER, "Y", FontId::proportional(9.0), muted());
    p.text(o + Vec2::new(-5.0, h / 2.0), Align2::CENTER_CENTER, "Z", FontId::proportional(9.0), muted());
}

impl App {
    fn tp_layer_color(&self, tp: &crate::toolpath::Toolpath) -> Color32 {
        let layer_id = tp.shape_ids.iter()
            .find_map(|&sid| self.doc.shapes.iter().find(|s| s.id == sid))
            .map(|item| item.layer)
            .unwrap_or(self.doc.layers.active);
        let colour_idx = self.doc.layers.get(layer_id).map_or(0, |l| l.colour);
        let c = crate::layers::PALETTE[colour_idx % crate::layers::PALETTE.len()];
        Color32::from_rgb(c[0], c[1], c[2])
    }
}

fn fmt_time(min: f64) -> String {
    let s = (min * 60.0).round() as i64;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

impl App {
    /// Carry out the commands a script sent since the last frame. Each is looked up in the tool
    /// registry and run on the app here (the UI thread), so pointer and keyboard commands play
    /// through the visible cursor and act on the real widgets and dialogs, exactly as a person would,
    /// for recordings. The script paces itself with `window`/`wait`.
    fn pump_commands(&mut self, ctx: &egui::Context) {
        let calls: Vec<control::Call> = self.control.rx.try_iter().collect();
        for call in calls {
            // WHY: a stopped script's line may already be on its way; it must not click, draw or put
            // a caption back. Only the engine's own winding down (and its idle polling) gets through.
            if self.script_stopping() && !matches!(call.tool.as_str(), "window" | "clear_overlays" | "recording_stop") {
                let _ = call.reply.send(control::ToolResult::err("the script was stopped".to_string()));
                continue;
            }
            let result = control::tools::dispatch(self, ctx, &call.tool, &call.args)
                .unwrap_or_else(|| control::ToolResult::err(format!("unknown tool {}", call.tool)));
            let _ = call.reply.send(result);
        }
        // the script engine waits on these frames: keep them coming
        ctx.request_repaint();
    }

    /// Pick the theme: follow the system, light or dark.
    /// Switch the interface language; it takes effect with the next frame.
    pub(super) fn set_lang(&mut self, ctx: &egui::Context, lang: crate::lang::Lang) {
        self.lang = lang;
        self.lang_chosen = true;
        lang.apply();
        ctx.request_repaint();
    }

    pub(super) fn set_theme_choice(&mut self, ctx: &egui::Context, choice: crate::theme::Choice) {
        self.theme_choice = choice;
        self.sync_theme(ctx);
    }

    /// Bring the colours in line with the choice (and with the system when it follows it).
    pub(super) fn sync_theme(&mut self, ctx: &egui::Context) {
        let dark = self.theme_choice.dark(ctx.system_theme());
        if dark != self.dark {
            self.dark = dark;
            crate::theme::apply(ctx, dark);
        }
    }
}



/// The rotate handle: a round knob with a circular arrow, as in PowerPoint.
fn rotate_knob(painter: &egui::Painter, at: Pos2, on: bool, locked: bool) {
    // a knob held by a relation is drawn in the colour of the relations, like a locked side
    let ink = if locked { CONSTRAINT } else { INK };
    painter.circle(at, 8.0, if on { ACCENT } else { Color32::WHITE }, Stroke::new(1.2_f32, if locked { CONSTRAINT } else { SELECT }));
    let stroke = Stroke::new(1.4_f32, ink);
    let r = 4.2;
    // three quarters of a circle, open at the top right, with the arrow head at its end
    let a0 = -std::f32::consts::FRAC_PI_4;
    let sweep = 1.5 * std::f32::consts::PI;
    let arc: Vec<Pos2> = (0..=16).map(|i| at + Vec2::angled(a0 + sweep * i as f32 / 16.0) * r).collect();
    let end = *arc.last().unwrap_or(&at);
    let ang = a0 + sweep;
    let tangent = Vec2::angled(ang + std::f32::consts::FRAC_PI_2);
    let normal = Vec2::angled(ang);
    painter.add(egui::Shape::line(arc, stroke));
    painter.add(egui::Shape::convex_polygon(vec![end + tangent * 2.6, end + normal * 2.2, end - normal * 2.2], ink, Stroke::NONE));
}
