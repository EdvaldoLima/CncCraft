//! Keyboard shortcuts in one table: which key does what. The menus and the "Tastenkürzel" window
//! read the same table, so what they show is what the keys do.

use egui::{InputState, Key};

/// Something a key can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Action {
    /// Switch the selected vector into node editing and back.
    NodeEdit,
    /// Cancel what is going on: a drag, the rotate mode, a line being drawn, the tool.
    Cancel,
    /// Finish the line being drawn.
    Apply,
    /// Close the line being drawn.
    ClosePolyline,
    /// Finish the line being drawn and start a new one.
    NextLine,
    Delete,
    Undo,
    Redo,
    SelectAll,
    /// Make the selection one group / take the outermost group apart.
    Group,
    Ungroup,
    Duplicate,
    Copy,
    Cut,
    Paste,
    New,
    Open,
    Save,
    SaveAs,
    View2D,
    View3D,
    FitView,
    /// Zoom in or out about the middle of the view (#112).
    ZoomIn,
    ZoomOut,
    /// Zoom so the selection fills the view.
    ZoomSelection,
    Shortcuts,
    /// The dimension mode: constrain distances.
    Dimension,
    /// The level/upright mode: keep a line level or upright.
    Align,
    /// The point-on-line (Coincident) mode: keep a point sitting on a line.
    OnLine,
    Tangent,
    /// A drawing tool by one key: L line, R rectangle, C circle.
    Select,
    Line,
    SplineTool,
    Rectangle,
    Circle,
    /// O: the offset tool.
    Offset,
    /// T: the trim tool (split a vector at its crossings).
    Trim,
}

/// One key combination.
pub(super) struct Shortcut {
    pub action: Action,
    pub key: Key,
    pub command: bool,
    pub shift: bool,
    pub what: crate::lang::Tr,
}

const fn sc(action: Action, key: Key, command: bool, shift: bool, what: crate::lang::Tr) -> Shortcut {
    Shortcut { action, key, command, shift, what }
}

pub(super) const SHORTCUTS: &[Shortcut] = &[
    sc(Action::NodeEdit, Key::N, false, false, tr!("Ausgewählten Vektor im Knotenmodus bearbeiten / zurück")),
    sc(Action::Dimension, Key::D, false, false, tr!("Bemaßen: Abstand zwischen Punkten und Linien festlegen")),
    sc(Action::Align, Key::H, false, false, tr!("Waagrecht/Senkrecht: eine Linie waagrecht oder senkrecht festlegen")),
    sc(Action::OnLine, Key::K, false, false, tr!("Punkt auf Linie (Coincident): einen Punkt auf einer Linie halten")),
    sc(Action::Tangent, Key::G, false, false, tr!("Tangente: eine Linie einen Kreis berühren lassen")),
    sc(Action::Select, Key::S, false, false, tr!("Auswählen (Selektionsmodus)")),
    sc(Action::Line, Key::L, false, false, tr!("Linie zeichnen")),
    sc(Action::SplineTool, Key::P, false, false, tr!("Spline zeichnen")),
    sc(Action::Rectangle, Key::R, false, false, tr!("Rechteck zeichnen")),
    sc(Action::Circle, Key::C, false, false, tr!("Kreis zeichnen")),
    sc(Action::Offset, Key::O, false, false, tr!("Vektoren versetzen")),
    sc(Action::Trim, Key::T, false, false, tr!("Vektoren an Kreuzungen trennen")),
    sc(Action::Cancel, Key::Escape, false, false, tr!("Abbrechen · Transformationsmodus verlassen")),
    sc(Action::Apply, Key::Enter, false, false, tr!("Übernehmen · Linie beenden")),
    sc(Action::ClosePolyline, Key::Tab, false, false, tr!("Linie schließen")),
    sc(Action::NextLine, Key::Space, false, false, tr!("Linie beenden und neue beginnen")),
    sc(Action::Delete, Key::Delete, false, false, tr!("Löschen")),
    sc(Action::Delete, Key::Backspace, false, false, tr!("Löschen")),
    sc(Action::Undo, Key::Z, true, false, tr!("Rückgängig")),
    sc(Action::Redo, Key::Z, true, true, tr!("Wiederholen")),
    sc(Action::SelectAll, Key::A, true, false, tr!("Alles auswählen")),
    sc(Action::Group, Key::G, true, false, tr!("Gruppieren (auch Gruppen in Gruppen)")),
    sc(Action::Ungroup, Key::G, true, true, tr!("Gruppe auflösen (eine Ebene)")),
    sc(Action::Duplicate, Key::D, true, false, tr!("Duplizieren")),
    sc(Action::Copy, Key::C, true, false, tr!("Kopieren")),
    sc(Action::Cut, Key::X, true, false, tr!("Ausschneiden")),
    sc(Action::Paste, Key::V, true, false, tr!("Einfügen")),
    sc(Action::New, Key::N, true, false, tr!("Neuer Job")),
    sc(Action::Open, Key::O, true, false, tr!("Öffnen")),
    sc(Action::Save, Key::S, true, false, tr!("Speichern")),
    sc(Action::SaveAs, Key::S, true, true, tr!("Speichern unter")),
    sc(Action::View2D, Key::F2, false, false, tr!("2D-Ansicht")),
    sc(Action::View3D, Key::F3, false, false, tr!("3D-Ansicht")),
    sc(Action::FitView, Key::F4, false, false, tr!("Ganze Ansicht")),
    sc(Action::ZoomSelection, Key::F5, false, false, tr!("Auf die Auswahl zoomen")),
    sc(Action::ZoomIn, Key::Plus, false, false, tr!("Vergrößern")),
    sc(Action::ZoomOut, Key::Minus, false, false, tr!("Verkleinern")),
    sc(Action::Shortcuts, Key::Slash, true, false, tr!("Diese Liste")),
];

/// What the mouse does with keys held.
pub(super) const WITH_MOUSE: &[(crate::lang::Tr, crate::lang::Tr)] = &[
    (tr!("⇧ + Klick"), tr!("Mehrere Objekte aus- und abwählen")),
    (tr!("⇧ beim Ziehen"), tr!("Einrasten aus")),
    (tr!("⌥ oder ⌃ beim Verschieben"), tr!("Kopie erstellen")),
    (tr!("Zwei Finger auf dem Trackpad"), tr!("Ansicht verschieben")),
    (tr!("Leertaste + Ziehen"), tr!("Ansicht verschieben")),
    (tr!("Trackpad zusammenziehen oder ⌘ + Scrollen"), tr!("Zoomen")),
    (tr!("Pfeiltasten"), tr!("Auswahl oder Knoten verschieben (⇧: zehnfach)")),
    (tr!("↑ ↓ in Maßfeldern"), tr!("Zwischen den Feldern wechseln")),
    (tr!("Formel und „=“"), tr!("Wert ausrechnen")),
];

impl Shortcut {
    fn pressed(&self, i: &InputState) -> bool {
        // a plain letter key (a tool key like S or D) also works with Shift held, as a capital letter
        let letter = !self.command && !self.shift && self.key.name().chars().count() == 1 && self.key.name().chars().all(|c| c.is_ascii_alphabetic());
        // WHY: on many keyboards + is typed with Shift (⇧= on a US one)
        let sign = matches!(self.key, Key::Plus | Key::Minus);
        // WHY on release (#112): Space held down and the mouse dragged moves the view; only a Space
        // let go without that ends the line (the app drops it after a pan)
        let hit = if self.key == Key::Space { i.key_released(Key::Space) } else { i.key_pressed(self.key) };
        i.modifiers.command == self.command && (i.modifiers.shift == self.shift || letter || sign) && !i.modifiers.alt && hit
    }

    /// How the keys are written in a menu: "⇧⌘Z" on a Mac, "Strg+Umschalt+Z" elsewhere.
    pub fn keys(&self) -> String {
        self.keys_as(cfg!(target_os = "macos"))
    }

    pub fn keys_as(&self, mac: bool) -> String {
        let mut s = String::new();
        if !mac {
            if self.command {
                s.push_str(&t!("Strg+"));
            }
            if self.shift {
                s.push_str(&t!("Umschalt+"));
            }
        } else {
            if self.shift {
                s.push('⇧');
            }
            if self.command {
                s.push('⌘');
            }
        }
        s.push_str(&match self.key {
            Key::Escape => t!("Esc"),
            Key::Enter => "↩".to_string(),
            Key::Tab => "⇥".to_string(),
            Key::Space => t!("Leertaste"),
            Key::Delete => t!("Entf"),
            Key::Backspace => "⌫".to_string(),
            Key::Slash => "/".to_string(),
            Key::Plus => "+".to_string(),
            Key::Minus => "-".to_string(),
            k => k.name().to_string(),
        });
        s
    }
}

/// Every action whose keys went down this frame, in table order.
pub(super) fn pressed(i: &InputState) -> Vec<Action> {
    let mut out: Vec<Action> = SHORTCUTS.iter().filter(|s| s.pressed(i)).map(|s| s.action).collect();
    // on a Mac the system turns ⌘C, ⌘X and ⌘V into copy, cut and paste events and sends no key for
    // them, so the keys of the table never see those three
    for e in &i.events {
        match e {
            egui::Event::Copy => out.push(Action::Copy),
            egui::Event::Cut => out.push(Action::Cut),
            egui::Event::Paste(_) => out.push(Action::Paste),
            _ => {}
        }
    }
    out.dedup();
    out
}

/// The keys of an action, for its menu entry ("" when it has none).
pub(super) fn keys_for(action: Action) -> String {
    SHORTCUTS.iter().find(|s| s.action == action).map(Shortcut::keys).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    /// How the help page writes the keys of `s`: "K", "⌘G", "⇧⌘S", "Esc", one entry per way
    /// (the German page says "Leertaste" and "Entf" where the English one says "Space" and "Del").
    fn written(s: &Shortcut) -> Vec<String> {
        let key: Vec<&str> = match s.key {
            Key::Escape => vec!["Esc"],
            Key::Enter => vec!["Enter"],
            Key::Tab => vec!["Tab"],
            Key::Space => vec!["Space", "Leertaste"],
            Key::Delete => vec!["Del", "Entf"],
            Key::Backspace => vec!["⌫"],
            Key::Slash => vec!["/"],
            Key::Plus => vec!["+"],
            Key::Minus => vec!["-"],
            _ => vec![s.key.name()],
        };
        let mods = format!("{}{}", if s.shift { "⇧" } else { "" }, if s.command { "⌘" } else { "" });
        key.into_iter().map(|k| format!("<kbd>{mods}{k}</kbd>")).collect()
    }

    /// The two bodies (English, German) of the shortcut help page, from the source of the help.
    fn help_page() -> [String; 2] {
        let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tools/docs_pages/erste_schritte.py")).unwrap();
        let page = &text[text.find("\"slug\": \"tastenkuerzel\"").expect("the shortcut page")..];
        let body = |marker: &str| {
            let at = page.find(marker).unwrap() + marker.len();
            page[at..at + page[at..].find("\"\"\"").unwrap()].to_string()
        };
        [body("\"body_en\": \"\"\""), body("\"body\": \"\"\"")]
    }

    #[test]
    fn the_help_page_lists_every_shortcut_and_no_other_tool_key() {
        for body in help_page() {
            for s in SHORTCUTS {
                assert!(written(s).iter().any(|w| body.contains(w.as_str())), "{:?} is not on the help page", written(s));
            }
            // a single letter on the page is a tool key, and every such key must exist
            for (at, _) in body.match_indices("<kbd>") {
                let rest = &body[at + 5..];
                let key = &rest[..rest.find("</kbd>").unwrap()];
                if key.len() == 1 && key.chars().all(|c| c.is_ascii_uppercase()) {
                    assert!(SHORTCUTS.iter().any(|s| !s.command && s.key.name() == key), "the help page names {key}, which is no shortcut");
                }
            }
        }
    }

    use super::*;

    #[test]
    fn no_two_entries_share_keys() {
        for (i, a) in SHORTCUTS.iter().enumerate() {
            for b in &SHORTCUTS[i + 1..] {
                assert!(!(a.key == b.key && a.command == b.command && a.shift == b.shift), "{:?} and {:?}", a.action, b.action);
            }
        }
    }

    #[test]
    fn every_key_a_tooltip_shows_is_in_the_table() {
        // the single letters the tool buttons name in their tooltips (`.shortcut("T")`)
        for src in [include_str!("layout/tool_column.rs"), include_str!("layout/canvas_bars.rs")] {
            for part in src.split(".shortcut(\"").skip(1) {
                let key = &part[..part.find('"').unwrap()];
                let found = SHORTCUTS.iter().any(|s| !s.command && !s.shift && s.key.name() == key);
                assert!(found, "the tooltip shows {key}, but no shortcut has it");
            }
        }
    }

    #[test]
    fn written_like_a_mac_menu() {
        rust_i18n::set_locale("de");
        let find = |a: Action| SHORTCUTS.iter().find(|s| s.action == a).unwrap();
        assert_eq!(find(Action::Redo).keys_as(true), "⇧⌘Z");
        assert_eq!(find(Action::Redo).keys_as(false), "Strg+Umschalt+Z");
        assert_eq!(find(Action::Copy).keys_as(true), "⌘C");
        assert_eq!(find(Action::NodeEdit).keys_as(true), "N");
        assert_eq!(find(Action::Delete).keys_as(true), "Entf");
    }

    fn key(i: &mut InputState, key: Key, pressed: bool, modifiers: egui::Modifiers) {
        i.events.push(egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers });
        i.modifiers = modifiers;
    }

    #[test]
    fn plus_zooms_in_with_or_without_shift_and_minus_zooms_out() {
        let mut i = InputState::default();
        key(&mut i, Key::Plus, true, egui::Modifiers::SHIFT);
        assert_eq!(pressed(&i), vec![Action::ZoomIn], "+ typed with Shift, as on a US keyboard");
        let mut i = InputState::default();
        key(&mut i, Key::Minus, true, egui::Modifiers::NONE);
        assert_eq!(pressed(&i), vec![Action::ZoomOut]);
        let mut i = InputState::default();
        key(&mut i, Key::Plus, true, egui::Modifiers::COMMAND);
        assert!(pressed(&i).is_empty(), "⌘+ is egui's zoom of the whole window, not the drawing's");
    }

    #[test]
    fn space_ends_the_line_when_it_is_let_go_not_when_it_goes_down() {
        let mut i = InputState::default();
        key(&mut i, Key::Space, true, egui::Modifiers::NONE);
        assert!(pressed(&i).is_empty(), "held down, it may still become a drag of the view");
        let mut i = InputState::default();
        key(&mut i, Key::Space, false, egui::Modifiers::NONE);
        assert_eq!(pressed(&i), vec![Action::NextLine]);
    }

    #[test]
    fn n_alone_is_node_edit_and_with_command_a_new_job() {
        let mut i = InputState::default();
        i.events.push(egui::Event::Key { key: Key::N, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE });
        i.keys_down.insert(Key::N);
        assert_eq!(pressed(&i), vec![Action::NodeEdit]);
        i.modifiers = egui::Modifiers::COMMAND;
        assert_eq!(pressed(&i), vec![Action::New]);
    }
}
