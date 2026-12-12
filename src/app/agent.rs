//! The agent API: the operations the [`crate::control`] tools carry out, as named `pub(crate)` methods
//! on [`App`]. The command files (one per command) call these instead of touching the app's
//! private state, so the tool set stays generic and the behaviour lives here with the app — the
//! same split GridCraft draws between its command crate and its engine commands.
//!
//! Pointer and keyboard actions are played through the visible [`super::demo`] cursor so a recording
//! shows them; the data operations act straight on the model and recompute.

use shape_edit::Guid;
use super::demo::Step;
use super::{App, DrawTool, ViewMode};
use crate::toolpath::Job;
use egui::{Key, Modifiers, PointerButton, Pos2};
use shape_edit::{Circle, Editable, Ellipse, Polygon, Rect as RectShape, Shape, Text};

/// Turn seconds into animation frames (60 fps), at least one.
fn frames(seconds: f64) -> u32 {
    (seconds * 60.0).round().max(1.0) as u32
}

impl App {
    // ---------------- pointer & keyboard (played through the visible cursor) ----------------

    /// Show or hide the virtual cursor.
    pub(crate) fn agent_cursor(&mut self, on: bool) -> Result<String, String> {
        self.demo.on = on;
        Ok(format!("cursor {}", if on { "on" } else { "off" }))
    }

    /// Glide the cursor to a screen point.
    pub(crate) fn agent_move_to(&mut self, p: Pos2) -> Result<String, String> {
        self.demo.push([Step::MoveTo(p)]);
        Ok("moving".into())
    }

    /// Click at a point with the left or right button.
    pub(crate) fn agent_click(&mut self, p: Pos2, right: bool) -> Result<String, String> {
        let b = if right { PointerButton::Secondary } else { PointerButton::Primary };
        self.demo.push([Step::MoveTo(p), Step::Press(b), Step::Wait(6), Step::Release(b), Step::Wait(4)]);
        Ok("clicked".into())
    }

    /// Double-click at a point.
    pub(crate) fn agent_double_click(&mut self, p: Pos2) -> Result<String, String> {
        let b = PointerButton::Primary;
        self.demo.push([Step::MoveTo(p), Step::Press(b), Step::Wait(3), Step::Release(b), Step::Wait(2), Step::Press(b), Step::Wait(3), Step::Release(b), Step::Wait(4)]);
        Ok("double-clicked".into())
    }

    /// Long-press at a point (opens a value for editing, like holding the mouse).
    pub(crate) fn agent_long_press(&mut self, p: Pos2) -> Result<String, String> {
        self.demo.push([Step::MoveTo(p), Step::Hold(34), Step::Wait(4)]);
        Ok("long-pressed".into())
    }

    /// Press at the first point, drag to the second and release.
    pub(crate) fn agent_drag(&mut self, from: Pos2, to: Pos2) -> Result<String, String> {
        self.demo.push([Step::MoveTo(from), Step::Press(PointerButton::Primary), Step::Wait(3), Step::MoveTo(to), Step::Wait(3), Step::Release(PointerButton::Primary), Step::Wait(4)]);
        Ok("dragged".into())
    }

    /// Type text into the focused field.
    pub(crate) fn agent_type_text(&mut self, text: &str) -> Result<String, String> {
        self.demo.push([Step::Type(text.to_string()), Step::Wait(2)]);
        Ok("typed".into())
    }

    /// Press a key with modifiers. Refuses the quit shortcut: a script must never close the program.
    pub(crate) fn agent_press_key(&mut self, key: Key, m: Modifiers) -> Result<String, String> {
        if m.command && key == Key::Q {
            return Err("a script may not quit the program".into());
        }
        self.demo.push([Step::Key(key, m), Step::Wait(2)]);
        Ok("key".into())
    }

    /// Open or close a panel — "tools" (the tool column on the left) or "milling" (the toolpath
    /// panel on the right) — the way a person does: the visible mouse glides to the panel's fold
    /// button (the chevron) and clicks it; the click itself folds or unfolds the panel. Nothing is
    /// clicked when the panel already is as asked. Returns {"panel", "open", "changed"}.
    pub(crate) fn agent_panel(&mut self, panel: &'static str, open: bool) -> Result<String, String> {
        let now = match panel {
            "tools" => self.tools_open,
            "milling" => self.paths_open,
            other => return Err(format!("unknown panel {other}")),
        };
        if now == open {
            return Ok(serde_json::json!({"panel": panel, "open": open, "changed": false}).to_string());
        }
        let key = if panel == "tools" { "panel.tools" } else { "panel.milling" };
        let Some(button) = self.control_rects.get(key).copied() else {
            return Err(format!("the {panel} panel's fold button is not on screen"));
        };
        self.run_script(super::agent_script::Script::new().move_to(button.center()).click());
        Ok(serde_json::json!({"panel": panel, "open": open, "changed": true}).to_string())
    }

    /// Click a button of the milling panel (the right sidebar) — `control` is "milling.preview",
    /// "milling.simulate" or "milling.export" — the way a person does: if the panel is folded, the
    /// mouse first clicks its chevron to open it, then glides to the button and clicks it. The
    /// button's own click does the work, so the result appears only once the mouse is there.
    pub(crate) fn agent_milling_button(&mut self, control: &'static str, what: &str) -> Result<String, String> {
        let mut script = super::agent_script::Script::new();
        if !self.paths_open {
            let Some(chevron) = self.control_rects.get("panel.milling").copied() else {
                return Err("the milling panel's fold button is not on screen".into());
            };
            script = script.move_to(chevron.center()).click();
        }
        // the button is looked up when the mouse sets off for it: the panel may only just have opened
        self.run_script(script.move_to_control(control).click());
        Ok(format!("clicking {what} in the toolpaths panel"))
    }

    /// Turn the "Show G-code motion" overlay on or off by clicking its checkbox in the milling
    /// panel (the panel is opened first if folded). Nothing is clicked when it is already as asked.
    pub(crate) fn agent_gcode_motion(&mut self, on: bool) -> Result<String, String> {
        if self.paths_in_3d == on {
            return Ok(serde_json::json!({"gcode_motion": on, "changed": false}).to_string());
        }
        let mut script = super::agent_script::Script::new();
        if !self.paths_open {
            let Some(chevron) = self.control_rects.get("panel.milling").copied() else {
                return Err("the milling panel's fold button is not on screen".into());
            };
            script = script.move_to(chevron.center()).click();
        }
        self.run_script(script.move_to_control("milling.gcode_motion").click());
        Ok(serde_json::json!({"gcode_motion": on, "changed": true}).to_string())
    }

    /// Set the replay speed of the visible cursor (1 normal, 2 twice as fast, 0.5 half as fast), or
    /// just report it when `speed` is `None`. Returns {"speed": …}, the speed now in use.
    pub(crate) fn agent_replay_speed(&mut self, speed: Option<f64>) -> Result<String, String> {
        if let Some(s) = speed {
            self.demo.set_speed(s as f32);
        }
        Ok(serde_json::json!({"speed": self.demo.speed()}).to_string())
    }

    /// Pause for a number of seconds (a beat for the viewer).
    pub(crate) fn agent_wait(&mut self, seconds: f64) -> Result<String, String> {
        self.demo.push([Step::Wait(frames(seconds))]);
        Ok("waiting".into())
    }

    /// Hold the script until the presenter gives the input named `key` (enter, space, maus_left,
    /// maus_right, button): until then the window reports busy and `waiting_for`. They can go on speaking
    /// meanwhile.
    pub(crate) fn agent_wait_for(&mut self, key: &str) -> Result<String, String> {
        use super::presenter::Continue;
        let input = Continue::parse(key).ok_or_else(|| format!("unknown key `{key}`: use one of {}", Continue::NAMES.join(", ")))?;
        self.presenter.waiting = Some(input);
        // the "Weiter" button lives in the teleprompter: it must be on screen to be clicked
        if input == Continue::Button {
            self.script_open = true;
        }
        Ok(format!("waiting for {}", input.name()))
    }

    /// `avatar show=<corner> [camera=<n>]` or `avatar hide`: show the presenter's camera picture,
    /// round, in a corner of the window (and so in the recording), move it, or take it away.
    pub(crate) fn agent_avatar(&mut self, ctx: &egui::Context, show: Option<&str>, hide: bool, camera: Option<f64>, diameter: Option<f64>) -> Result<String, String> {
        use super::presenter::Corner;
        let camera = match camera {
            None => None,
            Some(n) if n >= 0.0 && n.fract() == 0.0 && n <= u32::MAX as f64 => Some(n as u32),
            Some(n) => return Err(format!("camera must be a camera number 0, 1, 2 …, not {n}")),
        };
        let diameter = match diameter {
            None => None,
            Some(d) if d.is_finite() && d > 0.0 => Some(d as f32),
            Some(d) => return Err(format!("diameter must be a size in points greater than 0, not {d}")),
        };
        match (show, hide) {
            (Some(_), true) => Err("give either show=<position> or hide, not both".into()),
            (None, true) if camera.is_some() || diameter.is_some() => Err("camera and diameter go with show=<position>, not with hide".into()),
            (None, true) => Ok(if self.avatar_hide() { "avatar hidden".into() } else { "no avatar was shown".into() }),
            (None, false) => Err(format!("give show=<position> ({}) or hide", Corner::NAMES.join(", "))),
            (Some(name), false) => {
                let corner = Corner::parse(name).ok_or_else(|| format!("unknown position `{name}`: use one of {}", Corner::NAMES.join(", ")))?;
                let opened = self.avatar_show(ctx, corner, camera, diameter);
                let cam = self.presenter.avatar.as_ref().map_or(0, |a| a.camera);
                Ok(if opened { format!("avatar shows camera {cam} at {}", corner.name()) } else { format!("avatar moved to {}", corner.name()) })
            }
        }
    }

    /// The positions `avatar show=…` takes.
    pub(crate) fn avatar_positions() -> &'static [&'static str] {
        &super::presenter::Corner::NAMES
    }

    /// The names `wait key=…` takes.
    pub(crate) fn wait_key_names() -> &'static [&'static str] {
        &super::presenter::Continue::NAMES
    }

    /// Show `text` in the teleprompter as what to speak now. The first `teleprompt` of a run shows
    /// at once; a later one holds the script (the teleprompter shows "Weiter") on the text showing
    /// now until the presenter clicks it, then shows this text. An empty text takes it off.
    pub(crate) fn agent_teleprompt(&mut self, text: &str) -> Result<String, String> {
        let text = text.trim();
        let held = self.teleprompt((!text.is_empty()).then(|| text.to_string()));
        Ok(if held {
            "teleprompter waits for Weiter, then shows the text".into()
        } else if text.is_empty() {
            "teleprompter cleared".into()
        } else {
            "teleprompter shows the text".into()
        })
    }

    // ---------------- commands (run a catalog command by id) ----------------

    /// Run a command from [`crate::control::commands`] by its stable id. When the command lives in a
    /// real menu and that menu is on screen, it is carried out **through the visible menu** — the
    /// cursor opens the menu and clicks the item (see [`super::menu_drive`]) — so a recording shows
    /// a person using the menu. Otherwise (or as a fallback) the action runs directly. Commands that
    /// take arguments are tools of their own.
    pub(crate) fn run_command(&mut self, id: &str) -> Result<String, String> {
        let Some(cmd) = crate::control::commands::find(id) else {
            return Err(format!("unknown command {id}"));
        };
        // the buttons of the toolpaths panel on the right are clicked there, where a person finds
        // them: the mouse opens the panel if needed and clicks the button
        if cmd.path.key() == crate::control::commands::TOOLPATHS_PANEL {
            return match id {
                "toolpath.simulate" => self.agent_milling_button("milling.simulate", &cmd.label.get()),
                "toolpath.gcodeMotionOn" => self.agent_gcode_motion(true),
                "toolpath.gcodeMotionOff" => self.agent_gcode_motion(false),
                "toolpath.preview" => self.agent_milling_button("milling.preview", &cmd.label.get()),
                "toolpath.recomputeAll" => self.agent_milling_button("milling.recompute", &cmd.label.get()),
                // the operations: the button of the same name
                _ => self.agent_milling_button(super::layout::op_control(id.trim_start_matches("toolpath.")), &cmd.label.get()),
            };
        }
        // menu commands are driven through the visible menu when it is available
        if let Some(menu) = crate::control::commands::menu_name(cmd) {
            if self.start_menu_drive(cmd.id, menu) {
                return Ok(format!("opening {} › {} in the menu", t!(menu), cmd.label.get()));
            }
        }
        self.run_command_direct(id)
    }

    /// Carry out a command's effect directly, without the visible menu (the fallback, and the path
    /// for commands that have no menu).
    pub(crate) fn run_command_direct(&mut self, id: &str) -> Result<String, String> {
        use super::shortcuts::Action::*;
        if crate::control::commands::find(id).is_none() {
            return Err(format!("unknown command {id}"));
        }
        match id {
            "file.new" => self.run(New),
            "file.open" => self.run(Open),
            "file.save" => self.run(Save),
            "file.saveAs" => self.run(SaveAs),
            "file.exportToolpaths" => self.export_dialog = true,
            "file.startPage" => self.start_page = true,
            "edit.undo" => self.run(Undo),
            "edit.redo" => self.run(Redo),
            "edit.cut" => self.run(Cut),
            "edit.copy" => self.run(Copy),
            "edit.paste" => self.run(Paste),
            "edit.duplicate" => self.run(Duplicate),
            "edit.delete" => self.run(Delete),
            "edit.group" => self.run(Group),
            "edit.ungroup" => self.run(Ungroup),
            "edit.selectAll" => self.run(SelectAll),
            "edit.nodeEdit" => self.run(NodeEdit),
            "edit.jobSetup" => self.job_dialog = Some((self.doc.job.clone(), false)),
            "edit.cancel" => self.run(Cancel),
            "tool.select" => self.run(Select),
            "tool.line" => self.run(Line),
            "tool.spline" => self.run(SplineTool),
            "tool.rectangle" => self.run(Rectangle),
            "tool.circle" => self.run(Circle),
            "tool.offset" => self.run(Offset),
            "tool.dimension" => self.run(Dimension),
            "tool.align" => self.run(Align),
            "view.2d" => self.run(View2D),
            "view.3d" => self.run(View3D),
            "view.fit" => self.run(FitView),
            "view.toggleDimensions" => self.show_dims = !self.show_dims,
            "toolpath.profile" => self.open_editor("profile"),
            "toolpath.pocket" => self.open_editor("pocket"),
            "toolpath.drill" => self.open_editor("drill"),
            "toolpath.vcarve" => self.open_editor("vcarve"),
            "toolpath.cutout" => self.open_editor("cutout"),
            "toolpath.recomputeAll" => self.recompute_all(),
            "toolpath.preview" => self.start_preview(false),
            "toolpath.simulate" => self.start_preview(true),
            other => return Err(format!("command {other} has no binding")),
        }
        Ok(format!("ran {id}"))
    }

    // ---------------- shapes ----------------

    fn add_and_select(&mut self, shape: impl Into<Shape>) -> Guid {
        let id = self.add_shape(shape);
        self.edit.selection = vec![id];
        id
    }

    /// Add a rectangle; returns its id.
    pub(crate) fn agent_rectangle(&mut self, cx: f64, cy: f64, w: f64, h: f64, corner_radius: Option<f64>) -> Guid {
        let mut r = RectShape::new([cx, cy], w, h);
        if let Some(cr) = corner_radius {
            r.corner_radius = cr;
        }
        self.add_and_select(r)
    }

    /// Add a circle; returns its id.
    pub(crate) fn agent_circle(&mut self, cx: f64, cy: f64, radius: f64) -> Guid {
        self.add_and_select(Circle::new([cx, cy], radius))
    }

    /// Add an ellipse by full width/height; returns its id.
    pub(crate) fn agent_ellipse(&mut self, cx: f64, cy: f64, w: f64, h: f64) -> Guid {
        self.add_and_select(Ellipse::new([cx, cy], w / 2.0, h / 2.0))
    }

    /// Add a regular polygon; returns its id.
    pub(crate) fn agent_polygon(&mut self, cx: f64, cy: f64, radius: f64, sides: u32) -> Guid {
        self.add_and_select(Polygon::new([cx, cy], radius, sides.max(3)))
    }

    /// Add text in the font `font` (a full font name or a family; `None` for the built-in font),
    /// bold and/or italic if asked and the family has it; returns its id, or why the font can't be
    /// used.
    pub(crate) fn agent_text(&mut self, cx: f64, cy: f64, text: &str, height: f64, font: Option<&str>, bold: bool, italic: bool) -> Result<Guid, String> {
        let font = shape_edit::fonts::resolve(font.unwrap_or(""), bold, italic).ok_or_else(|| format!("no font named {:?} is installed (list_fonts shows them)", font.unwrap_or("")))?;
        Ok(self.add_and_select(Text { font, ..Text::new([cx, cy], text, height) }))
    }

    /// The installed fonts as JSON, by family with their styles; `search` keeps the families whose
    /// name contains it (any case).
    pub(crate) fn agent_list_fonts(&self, search: Option<&str>) -> String {
        let words = search.unwrap_or("").to_lowercase();
        let families: Vec<serde_json::Value> = shape_edit::fonts::families()
            .iter()
            .filter(|f| f.name.to_lowercase().contains(&words))
            .map(|f| serde_json::json!({"family": f.name, "styles": f.faces.iter().map(|x| serde_json::json!({"font": x.name, "style": x.style, "weight": x.weight, "italic": x.italic})).collect::<Vec<_>>()}))
            .collect();
        let single_line: Vec<&str> = shape_edit::single_line::all().iter().map(|f| f.name.as_str()).filter(|n| n.to_lowercase().contains(&words)).collect();
        serde_json::json!({"built_in": shape_edit::fonts::BUILT_IN, "single_line": single_line, "families": families}).to_string()
    }

    /// Delete shapes by id.
    pub(crate) fn agent_delete_shapes(&mut self, ids: &[Guid]) -> Result<String, String> {
        self.push_undo();
        self.doc.shapes.retain(|s| !ids.contains(&s.id));
        self.sync_patterns();
        self.edit.retain_existing(&self.doc.shapes);
        self.recompute_all();
        Ok(format!("deleted {}", ids.len()))
    }

    /// Select shapes by id (clears the previous selection).
    pub(crate) fn agent_select(&mut self, ids: &[Guid]) -> Result<String, String> {
        self.edit.selection = self.doc.shapes.iter().filter(|s| ids.contains(&s.id)).map(|s| s.id).collect();
        Ok(format!("selected {}", self.edit.selection.len()))
    }

    /// Drag shape `id` with the visible mouse so the top-left corner of its outline box ends at
    /// (`left`, `top`) mm — like a person: the cursor glides to the shape (its centre, or a point on
    /// its outline where the centre does not pick it), presses, glides to the drop point and lets go.
    /// The move itself is the app's own drag, so the shape snaps to grid and construction lines (and
    /// attaches to a line it lands on) exactly as by hand; the final place can therefore differ a
    /// little from the one asked for. Returns {"id", "from", "to"}.
    /// Pour the text `text` into the closed outline `outline` ("Envelope"), or take it back out
    /// when `outline` is `None`.
    pub(crate) fn agent_text_fit(&mut self, text: Guid, outline: Option<Guid>) -> Result<String, String> {
        use shape_edit::vector::envelope::TextFit;
        let text_item = self.doc.shapes.iter().find(|s| s.id == text).ok_or("no shape with that text id")?;
        TextFit::check_text(text_item)?;
        match outline {
            Some(outline) => {
                let out_item = self.doc.shapes.iter().find(|s| s.id == outline).ok_or("no shape with that outline id")?;
                TextFit::check_outline(out_item)?;
                self.push_undo();
                self.doc.cons.text_fits.retain(|f| f.text != text);
                self.doc.cons.text_fits.push(TextFit { text, outline });
            }
            None => {
                self.push_undo();
                self.doc.cons.text_fits.retain(|f| f.text != text);
            }
        }
        self.apply_text_fits();
        Ok(serde_json::json!({"text": text, "outline": outline}).to_string())
    }

    /// A point in mm where the mouse can grab shape `id`: its centre when that picks it
    /// (rectangles, circles, ellipses, polygons, text), else the middle of its first outline segment
    /// (vectors are picked on their line). `None` when the shape has no outline.
    fn shape_grab_point(&self, id: Guid) -> Option<[f64; 2]> {
        let item = self.doc.shapes.iter().find(|s| s.id == id)?;
        let (lo, hi) = item.bounds()?;
        let tolerance = 3.0 / self.zoom as f64;
        let centre = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
        if item.hit(centre, tolerance) {
            return Some(centre);
        }
        let first = item.shape.contours().into_iter().find_map(|c| c.segments().next());
        first.map(|(a, b)| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0])
    }

    pub(crate) fn agent_drag_shape(&mut self, id: Guid, left: f64, top: f64) -> Result<String, String> {
        let item = self.doc.shapes.iter().find(|s| s.id == id).ok_or_else(|| format!("no shape with id {id}"))?;
        if item.hidden || item.frozen {
            return Err(format!("shape {id} is hidden or locked and cannot be dragged"));
        }
        let (lo, hi) = item.bounds().ok_or_else(|| format!("shape {id} has no size"))?;
        // where to grab it: the centre where that picks it (rectangles, circles, ellipses, polygons,
        // text), else the middle of its first outline segment — vectors are picked on their line
        let tolerance = 3.0 / self.zoom as f64;
        let centre = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
        let grab = if item.hit(centre, tolerance) {
            centre
        } else {
            let first = item.shape.contours().into_iter().find_map(|c| c.segments().next());
            first.map(|(a, b)| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]).ok_or_else(|| format!("shape {id} has no outline to grab"))?
        };
        // the box's top-left is (lo.x, hi.y): y grows upwards
        let drop = [grab[0] + left - lo[0], grab[1] + top - hi[1]];
        let (from, to) = (self.to_screen(grab), self.to_screen(drop));
        if !self.canvas_rect.contains(from) || !self.canvas_rect.contains(to) {
            return Err("the shape or its target is outside the visible drawing; run view_fit first".into());
        }
        let script = super::agent_script::Script::new()
            // a drag moves shapes in the 2D view with the select tool
            .act(|app, _| {
                app.mode = ViewMode::TwoD;
                if app.tool != DrawTool::Select {
                    app.pick_tool(DrawTool::Select);
                }
            })
            .move_to(from)
            .press()
            .move_to(to)
            .release();
        self.run_script(script);
        Ok(serde_json::json!({"id": id, "from": {"left": lo[0], "top": hi[1]}, "to": {"left": left, "top": top}}).to_string())
    }

    /// The ids of the current selection (for tools that report what they changed).
    pub(crate) fn selection_ids(&self) -> Vec<Guid> {
        self.edit.selection.clone()
    }

    /// Create or change a document variable.
    pub(crate) fn agent_set_variable(&mut self, name: &str, expression: &str) -> Result<String, String> {
        // the same rule as the name field (#42): a script can't make a name no formula can read
        if !shape_edit::calc::is_valid_name(name) {
            return Err(format!("invalid name {name:?}: a variable name starts with a letter and holds only a-z, A-Z, 0-9 and _"));
        }
        self.push_undo();
        self.doc.vars.set(name, expression);
        self.vars_dirty = true;
        Ok(format!("{name} = {expression}"))
    }

    // ---------------- constraints ----------------

    /// Set a distance (a "D" dimension) the way a person does, all with the visible mouse: press D,
    /// click the first end (`shape1`'s `location1`, the reference), click the second (`shape2`'s
    /// `location2`, whose shape moves), click beside them to place the dimension, type `value` (a
    /// number, formula or variable; none keeps the distance as it is) into the field that opens,
    /// Enter, and Esc to leave the mode. A shape is its id, or `plate` for the material plate
    /// (which never moves, so it is always the reference; it offers its four sides only). `axis` (horizontal, vertical, aligned)
    /// is for two points only — a line sets the direction itself; without it two points are measured
    /// across the way they lie farther apart. Everything is checked first, so a wrong end or value
    /// fails here and nothing is clicked. Returns {"from", "to", "axis", "value"}.
    pub(crate) fn agent_dimension(&mut self, shape1: &str, location1: &str, shape2: &str, location2: &str, value: Option<String>, axis: Option<&str>) -> Result<String, String> {
        use shape_edit::constraints::{anchor_spot, pickable, placement_for, Anchor, Axis, Distance, ANCHOR_NAMES, PLATE};
        if self.start_page {
            return Err("no drawing is open: run new_job first".into());
        }
        let shape_id = |s: &str| -> Result<Guid, String> {
            let s = s.trim();
            if s.eq_ignore_ascii_case("plate") {
                Ok(PLATE)
            } else {
                s.parse::<Guid>().map_err(|_| format!("`{s}` is not a shape: give a shape id or plate"))
            }
        };
        let anchor = |shape: &str, location: &str| -> Result<Anchor, String> {
            Anchor::named(shape_id(shape)?, location).ok_or_else(|| format!("unknown location `{location}`: use {}, node<N> or segment<N>", ANCHOR_NAMES.join(", ")))
        };
        let (mut from, mut to) = (anchor(shape1, location1)?, anchor(shape2, location2)?);
        let items = self.with_plate();
        pickable(&items, from)?;
        pickable(&items, to)?;
        // the plate never moves: it is always the reference (as the dimension mode does it)
        let swapped = to.shape() == PLATE && from.shape() != PLATE;
        if swapped {
            std::mem::swap(&mut from, &mut to);
        }
        let points = matches!((from, to), (Anchor::Point(..), Anchor::Point(..)));
        let asked = match axis.map(|a| a.trim().to_ascii_lowercase()) {
            None => None,
            Some(a) => Some(match a.as_str() {
                "horizontal" => Axis::Horizontal,
                "vertical" => Axis::Vertical,
                "aligned" => Axis::Aligned,
                _ => return Err(format!("unknown axis `{a}`: use horizontal, vertical or aligned")),
            }),
        };
        if asked.is_some() && !points {
            return Err("axis is for a distance between two points; at a line the distance is measured across the line".into());
        }
        let probe = Distance { from, to, axis: Axis::Aligned, expr: String::new(), place: [0.0, 0.0], offset: None };
        probe.check(&items)?;
        let m = probe.measure(&items).ok_or("the two ends cannot be measured")?;
        let axis = match asked {
            Some(a) => a,
            None if points && (m.b[0] - m.a[0]).abs() >= (m.b[1] - m.a[1]).abs() => Axis::Horizontal,
            None if points => Axis::Vertical,
            None => Axis::Aligned,
        };
        Distance { axis, ..probe.clone() }.check(&items)?;
        // the value is checked now, so a wrong one fails here rather than in the open field
        let value = value.map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
        if let Some(v) = &value {
            let n = shape_edit::calc::eval(v, &self.doc.derived.vars_resolved).map_err(|e| format!("value `{v}`: {}", crate::lang::calc_message(&e)))?;
            if n <= 0.0 {
                return Err(format!("value `{v}` must be greater than 0"));
            }
        }
        // where the mouse clicks: both ends, and beside them where the dimension goes (the other side
        // when that one is outside the view)
        let off = 30.0 / self.zoom as f64;
        let ends = [anchor_spot(&items, from), anchor_spot(&items, to)];
        let [Some(end1), Some(end2)] = ends.map(|p| p.map(|p| self.to_screen(p))) else {
            return Err("one of the ends cannot be found".into());
        };
        if !self.canvas_rect.contains(end1) || !self.canvas_rect.contains(end2) {
            return Err("an end is outside the visible drawing; run view_fit first".into());
        }
        let place = [false, true]
            .into_iter()
            .map(|flip| self.to_screen(placement_for(&m, axis, points, off, flip)))
            .find(|p| self.canvas_rect.contains(*p))
            .ok_or("there is no room for the dimension in the visible drawing; run view_fit first")?;

        let mut script = super::agent_script::Script::new()
            // the dimension mode starts fresh: leave it first if it is on
            .act(|app, _| {
                app.mode = ViewMode::TwoD;
                if app.dim_mode.is_some() {
                    app.dim_mode = None;
                    app.distance_edit = None;
                }
            })
            .key(Key::D)
            .act(|app, _| {
                if app.dim_mode.is_none() {
                    app.abort_script();
                }
            })
            .move_to(end1)
            .click()
            // the clicks land on the ends; where another point shares the spot, the pick is made sure
            .act(move |app, _| app.set_dimension_picks(Some(from), None))
            .move_to(end2)
            .click()
            .act(move |app, _| app.set_dimension_picks(Some(from), Some(to)))
            .move_to(place)
            .click()
            .act(|app, _| {
                if app.distance_edit.is_none() {
                    app.abort_script();
                }
            });
        script = match &value {
            Some(v) => script.type_replacing(v.clone()),
            None => script.enter(),
        };
        script = script.act(|app, _| {
            // a value the field refused (the variables changed meanwhile): close it
            app.distance_edit = None;
            // the mode stays on after a dimension: Esc leaves it, visibly (D again stays in it)
            if app.dim_mode.is_some() {
                app.run_script_next(super::agent_script::Script::new().key(Key::Escape));
            }
        });
        self.run_script(script);
        let shape_name = |id: Guid| if id == PLATE { serde_json::json!("plate") } else { serde_json::json!(id) };
        let end = |a: Anchor, location: &str| serde_json::json!({"shape": shape_name(a.shape()), "location": location.trim().to_ascii_lowercase()});
        let (loc_from, loc_to) = if swapped { (location2, location1) } else { (location1, location2) };
        let axis_name = match axis {
            Axis::Horizontal => "horizontal",
            Axis::Vertical => "vertical",
            Axis::Aligned => "aligned",
        };
        Ok(serde_json::json!({"from": end(from, loc_from), "to": end(to, loc_to), "axis": axis_name, "value": value.unwrap_or_else(|| super::fields::fmt(m.d.abs()))}).to_string())
    }

    // ---------------- toolpaths ----------------

    /// Add a milling toolpath the way a person does — all through the UI, nothing in the background:
    /// the cursor goes to each shape and clicks it (the first plain, the rest with Shift, so they
    /// build one selection), opens the milling panel if it is folded, clicks the operation's button
    /// (which opens its editor, pre-filled with the material's depths and cutter), types `cut_depth`
    /// and the per-pass depth `max_depth_per_pass` into their fields when given (each a number or a
    /// variable/formula like `platte_d`), and clicks "Anwenden". Returns {"kind", "shape_ids"}.
    pub(crate) fn agent_add_toolpath(&mut self, kind: &str, ids: Vec<Guid>, cut_depth: Option<String>, max_depth_per_pass: Option<String>) -> Result<String, String> {
        if !matches!(kind, "profile" | "cutout" | "pocket" | "slot" | "drill" | "vcarve") {
            return Err("kind must be profile, cutout, pocket, slot, drill or vcarve".into());
        }
        if ids.is_empty() {
            return Err("shape_ids must list at least one shape".into());
        }
        let cut_depth = cut_depth.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        let max_depth_per_pass = max_depth_per_pass.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        // the shapes' grab points on screen (asked from the shapes, not guessed); all must be visible
        let mut points = Vec::with_capacity(ids.len());
        for &id in &ids {
            let p = self.shape_grab_point(id).ok_or_else(|| format!("shape {id} cannot be picked (unknown or has no outline)"))?;
            let at = self.to_screen(p);
            if !self.canvas_rect.contains(at) {
                return Err(format!("shape {id} is outside the visible drawing; run view_fit first"));
            }
            points.push(at);
        }
        let op = super::layout::op_control(kind);
        let mut script = super::agent_script::Script::new()
            // selecting and the operation buttons live in the 2D view with the select tool
            .act(|app, _| {
                app.mode = ViewMode::TwoD;
                if app.tool != DrawTool::Select {
                    app.pick_tool(DrawTool::Select);
                }
            })
            // clear any selection first (Escape), so only the wanted shapes end up selected
            .escape();
        // click each shape: the first replaces the selection, the rest add to it with Shift
        for (i, at) in points.iter().enumerate() {
            script = script.move_to(*at);
            if i == 1 {
                script = script.shift();
            }
            script = script.click();
        }
        if !points.is_empty() {
            script = script.no_mods();
        }
        // open the milling panel if it is folded, then click the operation to open its editor
        if !self.paths_open {
            if let Some(chevron) = self.control_rects.get("panel.milling").copied() {
                script = script.move_to(chevron.center()).click();
            }
        }
        script = script.move_to_control(op).click();
        // type the depths into their fields (through the UI) — a number or a variable/formula —
        // then apply
        if let Some(d) = &cut_depth {
            script = script.type_into_control("editor.cut_depth", d.clone());
        }
        if let Some(d) = &max_depth_per_pass {
            script = script.type_into_control("editor.stepdown", d.clone());
        }
        script = script.move_to_control("editor.apply").click();
        self.run_script(script);
        Ok(serde_json::json!({"kind": kind, "shape_ids": ids, "cut_depth": cut_depth, "max_depth_per_pass": max_depth_per_pass}).to_string())
    }

    /// Delete a toolpath by its index.
    pub(crate) fn agent_delete_toolpath(&mut self, index: i64) -> Result<String, String> {
        if index >= 0 && (index as usize) < self.doc.toolpaths.len() {
            let name = self.doc.toolpaths.remove(index as usize).name;
            self.recompute_all();
            Ok(format!("deleted {name}"))
        } else {
            Err("index out of range".into())
        }
    }

    // ---------------- job, files, view, windows ----------------

    /// Start a new job with the given size, thickness and material.
    pub(crate) fn agent_new_job(&mut self, width: f64, height: f64, thickness: f64, unit: shape_edit::units::Unit, material: Option<&str>) -> Result<String, String> {
        let mut job = Job { width, height, thickness, inches: unit == shape_edit::units::Unit::Inch, ..Job::default() };
        if let Some(m) = material {
            job.material = m.to_string();
        }
        // WHY: a script must not throw away unsaved work either; it can't wait for the answer, so it
        // is told, and the new job follows once the person has saved or discarded the changes (#11)
        if self.is_dirty() {
            self.guarded(None, crate::app::Pending::NewJobWith(job));
            return Err("unsaved changes: the person is asked to save or discard them first; the new job follows their answer".into());
        }
        self.new_job(job);
        // WHY now, not with the next frame: the script's next line may come in this one
        shape_edit::units::set(self.doc.unit());
        self.start_page = false;
        Ok("new job".into())
    }

    /// The material keys available for a job.
    pub(crate) fn agent_list_materials(&self) -> String {
        serde_json::json!({"materials": self.materials.sorted().iter().map(|m| m.key.clone()).collect::<Vec<_>>()}).to_string()
    }

    /// The cutters available for the current material.
    pub(crate) fn agent_list_tools(&self) -> String {
        let tools: Vec<serde_json::Value> = self.lib.tools_for(&self.doc.job.material).iter().map(|t| serde_json::json!({"name": t.name, "kind": format!("{:?}", t.kind), "diameter": self.doc.unit().rounded(t.diameter)})).collect();
        serde_json::json!({"material": self.doc.job.material, "tools": tools}).to_string()
    }

    /// Save the project to a path.
    pub(crate) fn agent_save_project(&self, path: &str) -> Result<String, String> {
        self.write_project(std::path::Path::new(path)).map(|_| format!("saved {path}"))
    }

    /// Export the visible toolpaths as G-code to a path.
    pub(crate) fn agent_export_gcode(&mut self, path: &str) -> Result<String, String> {
        // never write stale paths: if a change is still on its way to the toolpaths (noted but not
        // yet published, or being worked out in the background), the script must wait. The same
        // guard sits on the GUI export, so both ways out of the app check it.
        self.settle_document();
        if self.recompute_pending() {
            return Err("Werkzeugwege werden noch berechnet – vor dem Export warten, bis „busy“ falsch ist".into());
        }
        // WHY again: a script runs between frames, the list may not know its last change yet
        self.issues = self.doc.issues();
        let mut warnings: Vec<String> = self.issues.iter().map(|i| i.text.clone()).collect();
        warnings.extend(self.export_left_out());
        let done = self.export_gcode_to(std::path::Path::new(path))?;
        warnings.insert(0, done);
        Ok(warnings.join("\n⚠ "))
    }

    /// Switch to the 2D or 3D view the way a person does: the visible mouse glides to the "2D" or
    /// "3D" half of the slide toggle in the canvas bar and clicks it; the click switches the view
    /// (and the 3D view builds its cut preview when it first shows). Nothing is clicked when the view
    /// already is the one asked for. Returns {"mode", "changed"}.
    pub(crate) fn agent_view(&mut self, three_d: bool) -> Result<String, String> {
        let mode = if three_d { "3d" } else { "2d" };
        if (self.mode == ViewMode::ThreeD) == three_d {
            return Ok(serde_json::json!({"mode": mode, "changed": false}).to_string());
        }
        let Some(toggle) = self.control_rects.get("view.toggle").copied() else {
            return Err("the 2D/3D toggle is not on screen".into());
        };
        // the toggle has two halves, "2D" on the left and "3D" on the right: aim at the label asked for
        let half = toggle.width() / 2.0;
        let at = egui::pos2(toggle.left() + half * if three_d { 1.5 } else { 0.5 }, toggle.center().y);
        self.run_script(super::agent_script::Script::new().move_to(at).click());
        Ok(serde_json::json!({"mode": mode, "changed": true}).to_string())
    }

    /// Report the window, and — when `width`/`height` (logical points) are given — resize it first.
    /// A video wants a steady size, so set it before `recording_start`.
    pub(crate) fn agent_window(&mut self, ctx: &egui::Context, width: Option<f64>, height: Option<f64>, format: Option<&str>) -> Result<String, String> {
        let ppp = ctx.pixels_per_point();
        // the size asked for, in points: a platform format, or width/height as given
        let mut asked = None;
        if let Some(name) = format {
            let f = crate::recording::VideoFormat::by_name(name).ok_or_else(|| format!("unknown format `{name}`: use one of {}", crate::recording::VideoFormat::names().join(", ")))?;
            let screen = ctx.input(|i| i.viewport().monitor_size).map(|m| [m.x, m.y]);
            asked = Some(f.window_points(ppp, screen));
            self.video_format = Some(f);
        } else if width.is_some() || height.is_some() {
            let r = ctx.screen_rect();
            asked = Some([width.map(|w| w as f32).unwrap_or(r.width()), height.map(|h| h as f32).unwrap_or(r.height())]);
            self.video_format = None;
        }
        if let Some([w, h]) = asked {
            let size = egui::vec2(w.clamp(400.0, 8000.0), h.clamp(300.0, 8000.0));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
            ctx.request_repaint();
            // a playing script's teleprompter lines up with the new size
            self.presenter_redock(size);
        }
        // the window takes its new size on the next frame: report the size asked for
        let [w, h] = asked.unwrap_or([ctx.screen_rect().width(), ctx.screen_rect().height()]);
        let video = self.video_format.map(|f| {
            let (vw, vh) = f.video_size([w, h], ppp);
            serde_json::json!({"format": f.name, "width": vw, "height": vh})
        });
        Ok(serde_json::json!({
            "width": w,
            "height": h,
            "video": video,
            "busy": self.demo.busy() || self.menu_drive_busy() || self.script_busy() || self.presenter.waiting.is_some() || self.recompute_pending(),
            "waiting_for": self.presenter.waiting.map(|w| w.name()),
            "avatar": self.presenter.avatar.as_ref().map(|a| serde_json::json!({"position": a.corner.name(), "camera": a.camera, "status": a.status()})),
            "panels": {"tools": self.tools_open, "milling": self.paths_open},
            "view": if self.mode == ViewMode::ThreeD { "3d" } else { "2d" },
            "replay_speed": self.demo.speed(),
            "recording": self.recorder.as_ref().map(|r| r.path().display().to_string()),
        })
        .to_string())
    }

    /// Start recording the window to an `.mp4` file at `fps` frames per second (default
    /// [`DEFAULT_FPS`](crate::recording::DEFAULT_FPS)), the longest side at most `max_side` pixels —
    /// by default the size of the format the window was set to (`window format=…`), else
    /// [`DEFAULT_MAX_SIDE`](crate::recording::DEFAULT_MAX_SIDE).
    pub(crate) fn agent_recording_start(&mut self, path: &str, fps: Option<f64>, max_side: Option<f64>, area: Option<&str>) -> Result<String, String> {
        if self.recorder.is_some() {
            return Err("a recording is already running; stop it first with recording_stop".into());
        }
        let area = match area {
            None => crate::recording::RecordingArea::Window,
            Some(a) => crate::recording::RecordingArea::parse(a).ok_or_else(|| format!("area must be one of {}, not {a:?}", crate::recording::RecordingArea::NAMES.join(", ")))?,
        };
        // the whole-screen grab is macOS only; reject it cleanly here (before any file is opened)
        // rather than start a recording that breaks off on its first frame
        #[cfg(not(target_os = "macos"))]
        if area == crate::recording::RecordingArea::Screen {
            return Err("area=screen (recording the whole screen) is only on macOS; use area=window".into());
        }
        let fps = fps.map(|f| f.round() as u32).unwrap_or(crate::recording::DEFAULT_FPS);
        let max_side = max_side.map(|m| m.round() as u32).unwrap_or_else(|| self.video_format.map_or(crate::recording::DEFAULT_MAX_SIDE, |f| f.max_side()));
        // the sound comes from the avatar: if one is shown, its microphone goes into the recording
        let mic = self.presenter.avatar.as_ref().and_then(|a| a.microphone());
        let has_sound = mic.is_some();
        let rec = crate::recording::Recorder::start(std::path::Path::new(path), fps, max_side, mic)?;
        self.recorder = Some(rec);
        self.recording_area = area;
        // a whole-screen recording hides the desktop icons for its duration; the guard brings them back
        self.desktop_icons = (area == crate::recording::RecordingArea::Screen).then(crate::recording::screen::DesktopIcons::hide);
        self.recording_failed = None;
        Ok(serde_json::json!({"recording": path, "fps": fps, "sound": has_sound, "area": area.name()}).to_string())
    }

    /// Stop the recording and close the video file. When it broke off while running, say why.
    pub(crate) fn agent_recording_stop(&mut self) -> Result<String, String> {
        // the desktop icons (hidden for a screen recording) come back
        self.desktop_icons = None;
        if let Some(why) = self.recording_failed.take() {
            return Err(format!("the recording broke off while running: {why}"));
        }
        let rec = self.recorder.take().ok_or("no recording is running")?;
        let s = rec.stop()?;
        let sound = match &s.sound {
            crate::recording::SoundResult::Off => serde_json::json!(false),
            crate::recording::SoundResult::Recorded => serde_json::json!(true),
            crate::recording::SoundResult::Failed(why) => serde_json::json!({"recorded": false, "why": why}),
        };
        Ok(serde_json::json!({"file": s.path.display().to_string(), "frames": s.frames, "pictures": s.pictures, "seconds": s.seconds, "width": s.width, "height": s.height, "sound": sound}).to_string())
    }

    /// Open or close the script window (its own OS window).
    pub(crate) fn agent_script_window(&mut self, open: bool) -> Result<String, String> {
        self.script_open = open;
        Ok(format!("script window {}", if open { "open" } else { "closed" }))
    }

    /// Save a PNG of the window (without closing the app), taken at once — the start-up screenshot
    /// waits 110 frames for the window to settle; a running app is settled, so the frame counter
    /// starts just short of that and the picture shows the moment it was asked for.
    pub(crate) fn agent_screenshot(&mut self, path: &str) -> Result<String, String> {
        self.shot = Some((std::path::PathBuf::from(path), 109, false));
        Ok(format!("saving to {path}"))
    }

    /// A JSON summary of the drawing for the `state` tool: job, shapes and toolpaths.
    pub(crate) fn agent_state(&self) -> String {
        // lengths in the document's unit, as a script writes them (#40)
        let u = self.doc.unit();
        let shapes: Vec<serde_json::Value> = self.doc.shapes.iter().map(|s| {
            let kind = match &s.shape {
                Shape::Rect(_) => "rectangle",
                Shape::Circle(_) => "circle",
                Shape::Arc(_) => "arc",
                Shape::Ellipse(_) => "ellipse",
                Shape::Polygon(_) => "polygon",
                Shape::Text(_) => "text",
                Shape::Path(_) => "path",
                Shape::Spline(_) => "spline",
                Shape::Slot(_) => "slot",
                Shape::Compound(_) => "compound",
                Shape::RefImage(_) => "image",
                Shape::Generated(_) => "generated",
            };
            let (c, w, h) = match s.bounds() {
                Some((lo, hi)) => ([(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0], hi[0] - lo[0], hi[1] - lo[1]),
                None => ([0.0, 0.0], 0.0, 0.0),
            };
            serde_json::json!({"id": s.id, "kind": kind, "cx": u.rounded(c[0]), "cy": u.rounded(c[1]), "width": u.rounded(w), "height": u.rounded(h)})
        }).collect();
        let toolpaths: Vec<serde_json::Value> = self.doc.toolpaths.iter().enumerate().map(|(i, tp)| {
            serde_json::json!({"index": i, "name": tp.name, "tool": tp.tool.name, "cut_depth": u.rounded(tp.cut_depth)})
        }).collect();
        serde_json::json!({
            "job": {"width": u.rounded(self.doc.job.width), "height": u.rounded(self.doc.job.height), "thickness": u.rounded(self.doc.job.thickness), "unit": u.label(), "material": self.doc.job.material},
            "selection": self.edit.selection,
            "shapes": shapes,
            "toolpaths": toolpaths,
        }).to_string()
    }

}

/// The catalog command id a menu [`Action`](super::shortcuts::Action) belongs to, so a drawn menu
/// item can record its rect under that id for the visible-menu driver. `None` for actions that are
/// not catalog commands (or are reached another way).
pub(super) fn cmd_id_for_action(action: super::shortcuts::Action) -> Option<&'static str> {
    use super::shortcuts::Action::*;
    Some(match action {
        New => "file.new",
        Open => "file.open",
        Save => "file.save",
        SaveAs => "file.saveAs",
        Undo => "edit.undo",
        Redo => "edit.redo",
        Cut => "edit.cut",
        Copy => "edit.copy",
        Paste => "edit.paste",
        Duplicate => "edit.duplicate",
        Delete => "edit.delete",
        Group => "edit.group",
        Ungroup => "edit.ungroup",
        SelectAll => "edit.selectAll",
        NodeEdit => "edit.nodeEdit",
        View2D => "view.2d",
        View3D => "view.3d",
        FitView => "view.fit",
        _ => return None,
    })
}

