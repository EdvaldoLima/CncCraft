//! `--selftest`: drives the real window with synthetic mouse events, exactly as a person would
//! (move, press, drag in small steps, release), and checks what happened to the shapes. Prints a
//! line per check and exits with status 1 if any failed.

use shape_edit::Guid;
use super::{App, DrawTool};
use crate::geom::{Item, Pt};
use egui::{Event, Modifiers, PointerButton, Pos2, Vec2};
use shape_edit::{handle_point, selection_bounds, Dim, Editable, Handle, Shape};
use std::collections::VecDeque;

pub(super) type Check = Box<dyn Fn(&App) -> Result<String, String>>;

/// What the workspace holds before a stage runs. A feature-opening stage asks for a clean baseline
/// (empty, or the example drawing) so it runs isolated — no shapes or relations from an earlier
/// feature sit under its clicks (picture-214: an accumulated drawing made a "D" click hit the wrong
/// thing). `Keep` is the remainder not yet isolated; the aim is to retire it.
#[derive(Clone, Copy, PartialEq)]
enum Reset {
    /// Carry on with whatever is on the sheet (a stage not yet isolated).
    Keep,
    /// An empty job (no shapes, no toolpaths): the stage builds its own geometry.
    Empty,
    /// The example drawing (shapes and toolpaths).
    Example,
}

struct Stage {
    name: &'static str,
    /// Sets up the stage and returns the gesture plus the check to run after it.
    run: fn(&mut App) -> (Vec<Event>, Check),
    /// Keys held down during the gesture.
    held: Modifiers,
    /// The workspace this stage starts from (see [`Reset`]).
    reset: Reset,
    /// Builds the stage's own state right after the reset, before the frames that draw it: for
    /// gestures aimed at something only known once drawn (a value's label, a constraint's mark).
    prep: Option<fn(&mut App)>,
}

/// A stage on an empty workspace whose own state (built by `prep`) is drawn before its setup aims
/// the gesture.
const fn prepared(name: &'static str, prep: fn(&mut App), run: fn(&mut App) -> (Vec<Event>, Check)) -> Stage {
    Stage { name, run, held: Modifiers::NONE, reset: Reset::Empty, prep: Some(prep) }
}

/// A feature-opening stage on an empty workspace (builds its own geometry, runs isolated).
const fn feature(name: &'static str, run: fn(&mut App) -> (Vec<Event>, Check)) -> Stage {
    Stage { name, run, held: Modifiers::NONE, reset: Reset::Empty, prep: None }
}

/// A feature-opening stage on the example drawing.
const fn feature_on_example(name: &'static str, run: fn(&mut App) -> (Vec<Event>, Check)) -> Stage {
    Stage { name, run, held: Modifiers::NONE, reset: Reset::Example, prep: None }
}


pub(super) struct SelfTest {
    frame: u32,
    /// Frames the view has stayed the same, and how it looked (before the first stage).
    stable: u32,
    last_view: Option<(u32, u32, u32, Option<(u32, u32)>)>,
    stage: usize,
    queue: VecDeque<Event>,
    check: Option<Check>,
    settle: u32,
    failures: usize,
    /// A stage's reset has run and we are waiting for the view to re-fit (and the layout to settle)
    /// before the stage's setup turns world points into screen clicks.
    resetting: bool,
    /// Since when the current check has waited for the background work (toolpaths, bands) to land.
    /// A check runs only once that is done — the test's frames take about a millisecond, so a fixed
    /// number of frames was far too short for a job and its bands and made stages fail at random.
    busy_since: Option<std::time::Instant>
}

const STAGES: &[Stage] = &[
    feature_on_example("Größe über den linken Anfasser ändern", resize_left),
    feature_on_example("Kreis: der rechte Anfasser vergrößert", resize_corner),
    feature_on_example("Form verschieben", move_shape),
    feature_on_example("Rahmen aufziehen und auswählen: die drei Bohrungen des Beispiels", band_select),
    feature_on_example("Knoten ziehen", drag_node),
    feature("Rechteck an der Ecke einer anderen Form einrasten", draw_snapped_rect),
    feature_on_example("Breite als Formel eintippen", type_width),
    feature_on_example("Tab ins Höhenfeld, Klick in die Arbeitsfläche übernimmt", tab_then_click),
    feature_on_example("Drehmodus mit Waagrecht-Constraint: der Dreh-Anfasser dreht nichts", rotate_held_by_constraint),
    feature_on_example("Waagrecht-Constraint gewählt und Entf: er ist weg", constraint_delete),
    feature_on_example("Undo nach dem Löschen: der Waagrecht-Constraint ist wieder da", constraint_delete_undoes),
    feature_on_example("Gewählte Form erneut anklicken: Drehmodus", reclick_rotates),
    feature_on_example("Dreh-Anfasser über der Mitte: eine Vierteldrehung zeigt 90 °, die getippte Breite bleibt", rotate_by_handle),
    feature_on_example("Eckenradius am eigenen Griff ziehen", corner_radius_grip),
    feature_on_example("Taste N: Knotenmodus", node_key),
    Stage { name: "Mit ⌃ ziehen: Kopie", run: ctrl_copy, held: Modifiers::CTRL, reset: Reset::Example, prep: None },
    feature("Variablen mit Vervollständigung in Breite und Höhe", vars_typed),
    feature_on_example("Variable ändern: die Form folgt, untere linke Ecke bleibt", vars_changed),
    feature_on_example("Unbekannte Variable: das Feld bleibt offen", vars_invalid_stays_open),
    feature_on_example("Esc schließt das Feld, nichts wurde übernommen", vars_escape),
    feature_on_example("Gebundene Breite und Höhe lassen sich nicht ziehen", vars_locked_drag),
    feature_on_example("Variable umbenennen: Verwender ziehen nach, neuer Wert wirkt", vars_renamed),
    feature_on_example("Variable löschen: gebundene Größe wird zur Zahl", vars_deleted),
    feature("Maße anzeigen: die Werte der Auswahl werden gezeichnet", dims_shown),
    prepared("Kurzer Klick auf einen Wert ohne Constraint wählt nichts", rect_with_dims, dims_label_quick_click),
    prepared("Gedrückt halten auf dem Wert öffnet ihn zum Ändern", rect_with_dims, dims_label_click),
    prepared("Eingetippte Größe ist ein Abstands-Constraint wie mit D", rect_with_dims, typed_size_is_a_constraint),
    prepared("Constraint anklicken und Entf: der Wert bleibt, die Bindung fällt weg", rect_with_typed_width, delete_length_constraint),
    feature("Werte unverändert übernehmen ist kein Constraint", accept_untouched_values),
    feature("Bemaßen (D): zwei Ecken wählen, platzieren, Abstand eintippen", distance_by_mouse),
    prepared("Die bemaßte Form und die Maßlinie folgen, wenn die erste sich bewegt", dimensioned_pair, distance_follows),
    prepared("Ziehen am Wert verschiebt das Maß", dimensioned_pair, distance_label_drag),
    prepared("Undo nach dem Verschieben: das Maß ist wieder am alten Platz", dimensioned_pair, distance_label_drag_undoes),
    prepared("Bemaßen mit der Kante der Platte als Bezug", dimensioned_pair, distance_to_plate),
    feature("Zwei Punkte derselben Form bemaßen: die Form wird skaliert", distance_same_shape),
    feature("Eine Linie allein bemaßen: ihre Länge", distance_line_length),
    feature("D noch einmal: das Bemaßen bleibt an", distance_mode_stays),
    feature("Esc beendet das Bemaßen", distance_mode_off),
    feature("H: eine schräge Vektorlinie anklicken, sie wird waagrecht", align_line),
    prepared("Symbol anklicken und Entf: die Linie bleibt, das Constraint ist weg", aligned_line, align_delete),
    feature("Zwei Punkte zweier Formen: waagrecht, die zweite Form folgt", align_two_points),
    feature("H noch einmal: das Werkzeug bleibt an", align_mode_stays),
    feature("Esc beendet das Werkzeug Waagrecht/Senkrecht", align_mode_off),
    feature("K: Punkt einer Form auf die Kante einer anderen, die Form rückt auf die Linie", on_line_two_shapes),
    feature("Tangente + Segment löschen: der Kreis bleibt, die Tangente geht weg, Undo bringt beides zurück", tangent_segment_delete_and_undo),
    feature("Undo nach dem Löschen: die Tangente ist wieder da", tangent_delete_undo_restores),
    feature_on_example("Werkzeugweg-Liste: per Ziehen am Griff an eine andere Stelle", toolpath_list_drag),
    feature_on_example("Cutout hinzufügen, während gleich wieder neu gerechnet wird: er bleibt in der Liste und bekommt seine Bahnen", cutout_added_during_recompute),
    feature("Text in Form + Versatz-Geist: V-Carving auf dem Text und Cutout auf dem Geist werden beide berechnet", poured_text_with_offset_cutout),
    prepared("… die Form vergrößern: beide Werkzeugwege sind in kurzer Zeit neu berechnet, der Cutout bleibt", poured_text_prep, poured_text_outline_resized),
    feature("Tasten L, C, R wählen Linie, Kreis, Rechteck", tool_keys),
    feature("Taste S wählt den Selektionsmodus", tool_keys_back),
    prepared("Abstand zur Plattenkante: senkrecht verschieben bleibt frei", plate_held_rect, plate_constraint_drag_vertical),
    prepared("Abstand zur Plattenkante: die Höhe lässt sich ziehen", plate_held_rect, plate_constraint_resize_height),
    Stage { name: "Großes S (mit Umschalt) im Bemaßen-Modus wählt ebenfalls Auswählen", run: capital_s_leaves_dimension_mode, held: Modifiers::SHIFT, reset: Reset::Empty, prep: None },
    feature("Neue Variable: Dialog mit markiertem Namen, OK legt sie an", new_variable_focus),
    feature("Neue Variable: der Ausdruck vervollständigt vorhandene Variablen", new_variable_autocomplete),
    feature("Abstands-Constraint: der Wert vervollständigt Variablen (Enter, Tab)", distance_value_autocomplete),
    feature_on_example("Ebene ausblenden: Form nicht wählbar, nicht gefräst, nicht exportiert", layer_hidden),
    feature_on_example("Ebene wieder einblenden: Form wählbar und im Werkzeugweg", layer_shown),
    feature_on_example("Ebene sperren: Form bleibt sichtbar, ist aber nicht anklickbar", layer_locked),
    feature_on_example("Ebene entsperren: Form lässt sich wieder anklicken", layer_unlocked),
    feature_on_example("Auswählen (S): am Mittelpunkt der gewählten Form ziehen verschiebt sie", move_by_centre),
    feature_on_example("Auswählen (S): am Mittelpunkt einer nicht gewählten Form ziehen verschiebt sie", move_unselected_by_centre),
    feature_on_example("Vorschau und Export: ausgewählter, sichtbare und alle Werkzeugwege", scopes),
    feature_on_example("Werkzeugwechsel: Eintrag in der Liste und Frage beim Speichern", tool_changes),
    feature("Ungespeicherte Änderungen: Warnung vor dem Ersetzen und Schließen", unsaved_warning),
    feature("Ungespeicherte Änderungen: zuletzt geöffnete Datei und Skript-Befehl new_job fragen erst", unsaved_recent_and_script),
    feature("Ungespeicherte Änderungen: Beenden gleich nach einer Änderung fragt erst", quit_right_after_a_change),
    feature_on_example("Kopieren und Einfügen: Werkzeugweg und eigene Constraints kommen mit, Bezüge zu anderem nicht", copy_paste),
    feature_on_example("Einfügen, Rückgängig, Wiederholen: die Kopie samt ihrem Werkzeugweg ist wieder da", paste_undo_redo_keeps_toolpath),
    feature_on_example("⌘C und ⌘V (am Mac als Kopieren-/Einfügen-Ereignis) kopieren und fügen ein", cmd_c_cmd_v),
    feature("Nullpunkt-Schalter: Achsenkreuz im Blatt und in 3D zugleich aus und wieder an", origin_toggle),
    feature("DXF-Datei importieren: eine Gruppe, ein Klick wählt alle, Auflösen ist möglich", dxf_import_is_a_group),
    prepared("Gruppe auflösen: die Formen sind wieder einzeln, Gruppieren ist wieder möglich", imported_group_chosen, dxf_ungroup),
    prepared("Nach dem Auflösen: ein Klick auf den Kreis wählt nur den Kreis", imported_and_ungrouped, dxf_click_one_after_ungroup),
    feature("DXF mit nur einer Form: eine Gruppe aus einem Mitglied, Auflösen ist möglich", dxf_single_shape),
    feature_on_example("Form gewählt: genau die Werkzeugwege, die sie fräsen, leuchten in der Liste", toolpaths_of_selected_shape),
    prepared("Ziehen an der Linie (ohne Wert, Form nicht gewählt) verschiebt das Maß", dimensioned_pair_unchosen, distance_line_drag),
    feature("Gewählte Form: ihre Maßlinie lässt sich an der Linie und am Wert herausziehen", shape_dim_line_drag),
    feature_on_example("Simulation: in der Mitte des Reglers läuft sie in Echtzeit", simulation_in_real_time),
    feature("Trennen: eine gekreuzte Linie zerfällt an der Kreuzung in zwei Stücke", super::selftest_vector_ops::trim_splits_at_crossing),
    feature("Löschen: der angeklickte Vektor ist weg", super::selftest_vector_ops::erase_deletes_the_vector_clicked),
    feature("Verbinden: vom Ende eines Linienzugs zu einem freien Punkt verlängert ihn", super::selftest_vector_ops::connect_grows_the_polyline),
    feature("Verbinden: zwischen beiden Enden schließt den Linienzug", super::selftest_vector_ops::connect_closes_the_polyline),
    feature("Abrunden: die Ecke wird mit dem Radius aus dem Formular gerundet, der Eckpunkt bleibt", super::selftest_vector_ops::fillet_inner_rounds_the_corner),
    feature("Ohr: eine andere Ecke bekommt ein Ohr, die gerundete bleibt", super::selftest_vector_ops::fillet_outer_gives_an_ear),
    feature("Abrunden: Klick auf die gerundete Ecke wählt sie für ihren Radius", super::selftest_vector_ops::fillet_click_picks_the_corner),
    feature("Fase: die dritte Ecke wird gerade abgeschnitten, Rundung und Ohr bleiben", super::selftest_vector_ops::chamfer_cuts_the_corner),
    feature("Zusammenfügen: zwei Linien mit nahen Enden verschmelzen zu einem Linienzug, die Naht liegt in der Mitte", super::selftest_vector_ops::join_welds_loose_ends),
    feature("Übergang: Ende der einen, Anfang der anderen Linie: ein Spline ohne Knick", super::selftest_vector_ops::blend_links_two_lines),
    feature("Werkzeugweg-Dialog: die ComboBox ist immer über dem Dialog", combobox_above_dialog),
    feature("Tooltip: über dem Raster-Knopf erscheinen Überschrift, Text und links das Icon", tooltip_with_icon),
    feature("Tooltip: ein ausgegrautes Werkzeug zeigt seinen Tooltip und darunter den Grund", tooltip_on_disabled_tool),
    feature("Vervielfältigen: 3×2 Gitter, das Original bleibt, die Werte als Formel", array_grid),
    feature("Muster: die Urform verschieben nimmt die Kinder mit", pattern_source_moves),
    feature("Muster: die Urform größer machen macht alle Kinder größer, Kind-IDs bleiben", pattern_source_resized),
    feature("Muster: die Urform löschen löscht die Kinder", pattern_source_deleted),
    feature("Muster auflösen: die Kinder stehen für sich und bekommen den Werkzeugweg kopiert", pattern_ungroup),
    feature("Muster: die Kinder sind eingefroren (nur die Urform ist editierbar)", pattern_children_frozen),
    feature("Muster: speichern und wieder laden bringt die Kinder zurück", pattern_round_trip),
    feature("Muster: den Urkreis am Griff größer ziehen macht die Kinder mit groß", pattern_circle_grip),
    feature("Muster: den Durchmesser des Urkreises eintippen macht die Kinder mit groß", pattern_circle_typed),
    feature("D an: Ziehen bewegt nichts – weder ein Rechteck noch eine Linie (bewegt wird nur mit S)", dimension_mode_moves_nothing),
    prepared("Skriptbefehl dimension: die virtuelle Maus bemaßt Kante zu Kante, die zweite Form rückt nach", script_pair, dimension_command_edges),
    prepared("Skriptbefehl dimension: Ecke zur unteren Plattenkante; Ecke oder Mitte der Platte werden abgelehnt", script_pair, dimension_command_plate),
    feature("Skriptbefehle decoration und snap: die virtuelle Maus klickt die Schalter, nur wenn nötig", toolbar_switches_by_script),
    feature("Versatz (O): einen Kreis anklicken, Wert tippen – ein Geist entsteht, gebunden an die Form", offset_makes_a_ghost),
    prepared("Versatz: die Urform verschieben, der Geist folgt; er lässt sich nicht größer ziehen", offset_circle, offset_ghost_follows_and_is_driven),
    prepared("Versatz löschen: der Wert und das Geist-Shape verschwinden beide", offset_circle, offset_delete_removes_ghost),
    prepared("Teleprompter: das Skript zeigt den Sprechtext und wartet auf die Leertaste", teleprompter_started, teleprompter_waits),
    prepared("Teleprompter: während das Skript wartet, bedient die Person selbst, die virtuelle Maus folgt ihr", teleprompter_started, teleprompter_hand_while_waiting),
    prepared("Teleprompter: die Leertaste gibt frei, das zweite teleprompt hält auf „Weiter“", teleprompter_started, teleprompter_second_holds),
    prepared("Teleprompter: „Weiter“ zeigt den zweiten Text, das Skript läuft zu Ende und räumt auf", teleprompter_holding, teleprompter_released),
    feature("Skriptfenster schließen: Titel, Untertext, Avatar und die virtuelle Maus verschwinden aus dem Hauptfenster", closing_script_window_clears_overlays),
    feature("Nach einem Absturz: die beiseitegelegte Zeichnung wird angeboten und ungespeichert wiederhergestellt", restore_after_a_crash),
    // last: a new job clears the document the stages before worked on
    feature("Neuer Job: alle Hilfslinien in den Linealen sind weg", new_job_clears_guides),
    feature("Zwei Formen links und oben ausrichten: ihre Kanten liegen auf einer Linie", align_two_shapes),
    feature("Fixieren: ein Klick auf die Ecke heftet sie an", fix_by_click),
    prepared("Die fixierte Form wegziehen: sie bleibt, wo sie ist", fixed_rect, fixed_shape_stays),
    feature("Kreismuster: Form anklicken, dann den Mittelpunkt: das Muster steht mit diesem Mittelpunkt unter Eigenschaften", circle_pattern_picks_centre),
    feature("Kreismuster mit 4 Stück: die Kopien liegen gedreht rund um den Mittelpunkt", circle_pattern_made),
    prepared("Klick auf den Mittelpunkt des Kreismusters: das Muster ist gewählt", circle_pattern_of_four, circle_pattern_chosen),
    prepared("Entf mit gewähltem Muster: die Kopien sind weg, die Form bleibt", circle_pattern_chosen_prep, circle_pattern_deleted),
    feature("Bemaßen: freier Kreismuster-Mittelpunkt mit y-Maß, dazu x-Maß zur linken Plattenkante: beide halten, die Urform folgt", circle_centre_second_dimension),
    feature("Bemaßen: x-Maß am Kreismuster-Mittelpunkt, dessen y-Maßlinie direkt daneben liegt", circle_centre_x_beside_its_y_line),
];

/// A fresh rectangle; a 3×2 pattern (centre distances 25 mm X, 15 mm Y, columns from a formula)
/// applied directly. 6 rectangles in all, the source where it was, the next column 25 mm right,
/// the next row 15 mm down, all sharing the pattern's group.
fn array_grid(app: &mut App) -> (Vec<Event>, Check) {
    let id = app.add_shape(shape_edit::Rect::new([40.0, 150.0], 20.0, 10.0));
    app.edit.selection = vec![id];
    app.show_pattern_form(id);
    let d = super::PatternForm { source: id, group: None, cols: "1+2".into(), rows: "2".into(), dist_x: "25".into(), dist_y: "15".into(), circular: None, error: None };
    app.apply_pattern_form(&d);
    let check: Check = Box::new(move |app| {

        let group = app.doc.patterns.iter().find(|p| p.source == id).map(|p| p.group);
        let members = group.map(|g| app.doc.shapes.iter().filter(|s| s.groups.contains(&g)).count()).unwrap_or(0);
        // source centre 40/150: a copy one column right at 65/150, one row below at 40/135
        let centre = |app: &App, x: f64, y: f64| app.doc.shapes.iter().filter_map(|s| s.bounds()).any(|(lo, hi)| near((lo[0] + hi[0]) / 2.0, x, 1e-6) && near((lo[1] + hi[1]) / 2.0, y, 1e-6));
        let msg = format!("Gruppe {group:?} mit {members} Mitgliedern (erwartet 6), rechts: {}, unten: {}", centre(app, 65.0, 150.0), centre(app, 40.0, 135.0));
        if members == 6 && centre(app, 65.0, 150.0) && centre(app, 40.0, 135.0) {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![], check)
}

/// A pattern source, then the whole group moved by +100 in X: every child moves with it, so the
/// grid keeps its shape and the child that was one column right is still one column right.
fn pattern_source_moves(app: &mut App) -> (Vec<Event>, Check) {
    let id = app.add_shape(shape_edit::Rect::new([40.0, 60.0], 20.0, 10.0));
    app.edit.selection = vec![id];
    let d = super::PatternForm { source: id, group: None, cols: "2".into(), rows: "1".into(), dist_x: "25".into(), dist_y: "15".into(), circular: None, error: None };
    app.apply_pattern_form(&d);
    // move the whole group (source + child) by +100 mm in X
    let group = app.doc.patterns.iter().find(|p| p.source == id).map(|p| p.group).unwrap();
    let members: Vec<Guid> = app.doc.shapes.iter().filter(|s| s.groups.contains(&group)).map(|s| s.id).collect();
    for m in &members {
        if let Some(it) = app.doc.shapes.iter_mut().find(|s| s.id == *m) {
            *it = it.translated(100.0, 0.0);
        }
    }
    app.sync_patterns();
    let check: Check = Box::new(move |app| {
        let src_c = app.doc.shapes.iter().find(|s| s.id == id).and_then(|s| s.bounds()).map(|(lo, hi)| [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0]);
        // source now at 140/60, the child one column right at 165/60
        let child = app.doc.shapes.iter().filter_map(|s| s.bounds()).any(|(lo, hi)| near((lo[0] + hi[0]) / 2.0, 165.0, 1e-6) && near((lo[1] + hi[1]) / 2.0, 60.0, 1e-6));
        let msg = format!("Urform-Mitte {src_c:?}, Kind rechts bei 165/60: {child}");
        if matches!(src_c, Some(c) if near(c[0], 140.0, 1e-6) && near(c[1], 60.0, 1e-6)) && child {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![], check)
}

/// Children reference the source: resize the source and every child grows to the same size, while
/// each child keeps its id (so its toolpath binding survives). A 2×1 pattern of a 20×10 rectangle,
/// then the source set to 40×30.
fn pattern_source_resized(app: &mut App) -> (Vec<Event>, Check) {
    let id = app.add_shape(shape_edit::Rect::new([40.0, 100.0], 20.0, 10.0));
    app.edit.selection = vec![id];
    let d = super::PatternForm { source: id, group: None, cols: "2".into(), rows: "1".into(), dist_x: "60".into(), dist_y: "15".into(), circular: None, error: None };
    app.apply_pattern_form(&d);
    let group = app.doc.patterns.iter().find(|p| p.source == id).map(|p| p.group).unwrap();
    let child_before: Vec<Guid> = app.doc.shapes.iter().filter(|s| s.id != id && s.groups.contains(&group)).map(|s| s.id).collect();
    // resize the source to 40×30 (keeping its centre) and sync
    if let Some(it) = app.doc.shapes.iter_mut().find(|s| s.id == id) {
        it.shape = shape_edit::Rect::new([40.0, 100.0], 40.0, 30.0).into();
    }
    app.sync_patterns();
    let check: Check = Box::new(move |app| {
        let child_after: Vec<Guid> = app.doc.shapes.iter().filter(|s| s.id != id && s.groups.contains(&group)).map(|s| s.id).collect();
        let ids_kept = child_after == child_before;
        // the child one column right (source centre 40, distance 60 → child centre 100) is now 40×30
        let child_sized = app.doc.shapes.iter().find(|s| s.id != id && s.groups.contains(&group)).and_then(|s| s.bounds()).map(|(lo, hi)| (hi[0] - lo[0], hi[1] - lo[1]));
        let right = child_sized.is_some_and(|(w, h)| near(w, 40.0, 1e-6) && near(h, 30.0, 1e-6));
        let msg = format!("Kind-IDs gleich: {ids_kept} ({child_before:?} → {child_after:?}), Kind-Größe {child_sized:?} (erwartet 40×30)");
        if ids_kept && right {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![], check)
}

/// Deleting the source removes the whole pattern: no child is left and the pattern record is gone.
fn pattern_source_deleted(app: &mut App) -> (Vec<Event>, Check) {
    let id = app.add_shape(shape_edit::Rect::new([40.0, 30.0], 10.0, 10.0));
    app.edit.selection = vec![id];
    let d = super::PatternForm { source: id, group: None, cols: "3".into(), rows: "1".into(), dist_x: "15".into(), dist_y: "15".into(), circular: None, error: None };
    app.apply_pattern_form(&d);
    let group = app.doc.patterns.iter().find(|p| p.source == id).map(|p| p.group).unwrap();
    // delete the source: it is the whole selection
    app.edit.selection = vec![id];
    app.delete_selection();
    let check: Check = Box::new(move |app| {
        let left = app.doc.shapes.iter().filter(|s| s.groups.contains(&group)).count();
        let has_pattern = app.doc.patterns.iter().any(|p| p.group == group);
        let msg = format!("{left} Gruppenmitglieder übrig (erwartet 0), Muster noch da: {has_pattern}");
        if left == 0 && !has_pattern {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![], check)
}

/// A pattern with a toolpath on the source, then "Gruppe auflösen": the children become their own
/// shapes (no shared group), the pattern record is gone, and each former child now carries a copy
/// of the source's toolpath.
fn pattern_ungroup(app: &mut App) -> (Vec<Event>, Check) {
    let id = app.add_shape(shape_edit::Circle::new([60.0, 30.0], 4.0));
    app.edit.selection = vec![id];
    let d = super::PatternForm { source: id, group: None, cols: "3".into(), rows: "1".into(), dist_x: "12".into(), dist_y: "12".into(), circular: None, error: None };
    app.apply_pattern_form(&d);
    let group = app.doc.patterns.iter().find(|p| p.source == id).map(|p| p.group).unwrap();
    let children: Vec<Guid> = app.doc.shapes.iter().filter(|s| s.id != id && s.groups.contains(&group)).map(|s| s.id).collect();
    // a drill toolpath on the source (its id only)
    app.doc.toolpaths.push(crate::toolpath::default_toolpath("drill", &app.lib, &app.doc.job, vec![id]));
    app.edit.selection = vec![id];
    app.ungroup(&[id]);
    let check: Check = Box::new(move |app| {
        let still_grouped = app.doc.shapes.iter().any(|s| s.groups.contains(&group));
        let has_pattern = app.doc.patterns.iter().any(|p| p.group == group);
        let each_child_cut = children.iter().all(|c| app.doc.toolpaths.iter().any(|t| t.shape_ids == vec![*c]));
        let msg = format!("noch gruppiert: {still_grouped}, Muster da: {has_pattern}, jedes Kind hat Werkzeugweg: {each_child_cut}");
        if !still_grouped && !has_pattern && each_child_cut {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![], check)
}

/// After `freeze_pattern_children`, every child is frozen (passive ghost) and the source is not, so
/// only the source is picked and shows handles.
fn pattern_children_frozen(app: &mut App) -> (Vec<Event>, Check) {
    let id = app.add_shape(shape_edit::Rect::new([40.0, 170.0], 10.0, 10.0));
    app.edit.selection = vec![id];
    let d = super::PatternForm { source: id, group: None, cols: "3".into(), rows: "1".into(), dist_x: "15".into(), dist_y: "15".into(), circular: None, error: None };
    app.apply_pattern_form(&d);
    let group = app.doc.patterns.iter().find(|p| p.source == id).map(|p| p.group).unwrap();
    app.freeze_pattern_children();
    let check: Check = Box::new(move |app| {
        let children: Vec<&shape_edit::Item> = app.doc.shapes.iter().filter(|s| s.id != id && s.groups.contains(&group)).collect();
        let all_frozen = !children.is_empty() && children.iter().all(|s| s.frozen);
        let source_free = app.doc.shapes.iter().find(|s| s.id == id).is_some_and(|s| !s.frozen);
        let msg = format!("{} Kinder, alle eingefroren: {all_frozen}, Urform frei: {source_free}", children.len());
        if all_frozen && source_free {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![], check)
}

/// A pattern is saved (children are not stored, being references) and loaded back: the children
/// reappear, rebuilt from the source and the pattern record.
fn pattern_round_trip(app: &mut App) -> (Vec<Event>, Check) {
    let id = app.add_shape(shape_edit::Rect::new([40.0, 60.0], 10.0, 10.0));
    app.edit.selection = vec![id];
    let d = super::PatternForm { source: id, group: None, cols: "3".into(), rows: "2".into(), dist_x: "15".into(), dist_y: "15".into(), circular: None, error: None };
    app.apply_pattern_form(&d);
    let path = std::env::temp_dir().join(format!("cnccraft-pattern-{}.cnccraft", std::process::id()));
    let wrote = app.write_project(&path);
    app.open_path(path.clone());
    let _ = std::fs::remove_file(&path);
    let check: Check = Box::new(move |app| {
        // after loading, this pattern (by its source id) has six group members: source + 5 children
        let members = app.doc.patterns.iter().find(|p| p.source == id).map(|p| app.doc.shapes.iter().filter(|s| s.groups.contains(&p.group)).count()).unwrap_or(0);
        let msg = format!("Schreiben ok: {}, Muster nach Laden: {}, Gruppenmitglieder dieser Urform: {members} (erwartet 6)", wrote.is_ok(), app.doc.patterns.len());
        if wrote.is_ok() && members == 6 {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![], check)
}

/// Reproduces the circle bug: a pattern of a circle, then the source circle dragged larger by its
/// right handle. The children must grow to the same diameter (not stay small).
fn pattern_circle_grip(app: &mut App) -> (Vec<Event>, Check) {
    let id = app.add_shape(shape_edit::Circle::new([40.0, 60.0], 6.0));
    app.edit.selection = vec![id];
    let d = super::PatternForm { source: id, group: None, cols: "2".into(), rows: "1".into(), dist_x: "40".into(), dist_y: "40".into(), circular: None, error: None };
    app.apply_pattern_form(&d);
    let group = app.doc.patterns.iter().find(|p| p.source == id).map(|p| p.group).unwrap();
    let (lo, _) = bounds_of(app, id);
    let px = 40.0;
    let dx = px as f64 / app.zoom as f64;
    let check: Check = Box::new(move |app| {
        let src_w = bounds_of(app, id).1[0] - bounds_of(app, id).0[0];
        // the one child: its width should equal the source's new width
        let child_w = app.doc.shapes.iter().filter(|s| s.id != id && s.groups.contains(&group)).find_map(|s| s.bounds()).map(|(l, h)| h[0] - l[0]);
        let msg = format!("Urkreis-Breite jetzt {src_w:.1} mm, Kind-Breite {child_w:?} mm");
        if src_w > 11.0 && matches!(child_w, Some(w) if near(w, src_w, 0.1)) {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    let _ = (lo, dx);
    (drag(handle_screen(app, id, Handle::Right), Vec2::new(px, 0.0)), check)
}

/// Typing a new diameter for the source circle (the Properties path) must reach the children too,
/// not only dragging. Set the source to Ø 30 and check the child follows.
fn pattern_circle_typed(app: &mut App) -> (Vec<Event>, Check) {
    let id = app.add_shape(shape_edit::Circle::new([40.0, 120.0], 5.0));
    app.edit.selection = vec![id];
    let d = super::PatternForm { source: id, group: None, cols: "2".into(), rows: "1".into(), dist_x: "40".into(), dist_y: "40".into(), circular: None, error: None };
    app.apply_pattern_form(&d);
    let group = app.doc.patterns.iter().find(|p| p.source == id).map(|p| p.group).unwrap();
    let idx = app.doc.shapes.iter().position(|s| s.id == id).unwrap();
    // the same two calls a typed size in the Properties panel makes
    app.set_dimension(idx, Dim::Diameter, 30.0, None);
    app.propagate_source_dims(id);
    let check: Check = Box::new(move |app| {
        let src_w = bounds_of(app, id).1[0] - bounds_of(app, id).0[0];
        let child_w = app.doc.shapes.iter().filter(|s| s.id != id && s.groups.contains(&group)).find_map(|s| s.bounds()).map(|(l, h)| h[0] - l[0]);
        let msg = format!("Urkreis-Ø {src_w:.1} mm, Kind-Ø {child_w:?} mm");
        if near(src_w, 30.0, 0.1) && matches!(child_w, Some(w) if near(w, 30.0, 0.1)) {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![], check)
}

/// Resting the pointer on "Vereinen" with nothing selected: the same tip, and the reason below it.
fn tooltip_on_disabled_tool(app: &mut App) -> (Vec<Event>, Check) {
    app.edit.selection.clear();
    app.tools_open = true;
    let ctx = app.egui_ctx.clone().expect("the window has drawn a frame");
    ctx.data_mut(|d| d.remove::<super::tooltip::Shown>(super::tooltip::shown_id()));
    let at = ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new("cnccraft_union_button"))).map(|r| r.center()).unwrap_or_default();
    let mut events: Vec<Event> = vec![Event::PointerMoved(at + Vec2::new(0.0, 60.0))];
    events.extend((0..60).map(|_| Event::PointerMoved(at)));
    let check: Check = Box::new(move |app| {
        let shown = app.egui_ctx.as_ref().and_then(|c| c.data(|d| d.get_temp::<super::tooltip::Shown>(super::tooltip::shown_id())));
        let msg = format!("Knopf bei {at:?}, gezeigter Tooltip {shown:?}");
        if shown.as_ref().is_some_and(|(h, icon, _shortcut, reason)| h == "Vereinen" && *icon && reason.as_deref() == Some("Erst mindestens zwei Formen auswählen.")) {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (events, check)
}

/// Resting the pointer on a toolbar button shows its tip: the header, and the button's icon on the left.
fn tooltip_with_icon(app: &mut App) -> (Vec<Event>, Check) {
    let ctx = app.egui_ctx.clone().expect("the window has drawn a frame");
    ctx.data_mut(|d| d.remove::<super::tooltip::Shown>(super::tooltip::shown_id()));
    let at = ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new("cnccraft_grid_button"))).map(|r| r.center()).unwrap_or_default();
    // rest there for a second (60 frames): egui shows a tip once the pointer has stood still
    let events = (0..60).map(|_| Event::PointerMoved(at)).collect();
    let check: Check = Box::new(move |app| {
        let shown = app.egui_ctx.as_ref().and_then(|c| c.data(|d| d.get_temp::<super::tooltip::Shown>(super::tooltip::shown_id())));
        let msg = format!("Knopf bei {at:?}, gezeigter Tooltip {shown:?}");
        if shown == Some(("Am Raster einrasten".to_string(), true, None, None)) {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (events, check)
}

/// Selecting a shape lights up the toolpaths that cut it in the list, and only those; with nothing
/// selected nothing lights up.
fn toolpaths_of_selected_shape(app: &mut App) -> (Vec<Event>, Check) {
    let (k, id) = app.doc.toolpaths.iter().enumerate().find_map(|(k, t)| t.shape_ids.first().map(|id| (k, *id))).expect("the example has toolpaths");
    app.edit.selection = vec![id];
    let lit = app.toolpaths_of_selection();
    app.edit.selection.clear();
    let none = app.toolpaths_of_selection();
    let check: Check = Box::new(move |app| {
        let all_cut_it = lit.iter().all(|&i| app.doc.toolpaths[i].shape_ids.contains(&id));
        let others_do_not = (0..app.doc.toolpaths.len()).filter(|i| !lit.contains(i)).all(|i| !app.doc.toolpaths[i].shape_ids.contains(&id));
        let msg = format!("Form {id}: Werkzeugwege {lit:?} leuchten (erwartet auch {k}), alle fräsen sie: {all_cut_it}, die anderen nicht: {others_do_not}, ohne Auswahl {none:?}");
        if lit.contains(&k) && all_cut_it && others_do_not && none.is_empty() {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![], check)
}

/// A DXF line entity.
fn dxf_line(a: Pt, b: Pt) -> String {
    format!("  0\nLINE\n  8\n0\n 10\n{}\n 20\n{}\n 30\n0.0\n 11\n{}\n 21\n{}\n 31\n0.0\n", a[0], a[1], b[0], b[1])
}

/// Four loose lines that make a rectangle with the corners `lo` and `hi`.
fn dxf_rectangle(lo: Pt, hi: Pt) -> String {
    let corners = [lo, [hi[0], lo[1]], hi, [lo[0], hi[1]]];
    (0..4).map(|i| dxf_line(corners[i], corners[(i + 1) % 4])).collect()
}

/// Write a DXF file (R14, in millimetres, so it comes in without the window that asks for the
/// unit) with these entities to the temporary folder.
fn write_dxf(name: &str, entities: &str) -> std::path::PathBuf {
    let text = format!("  0\nSECTION\n  2\nHEADER\n  9\n$ACADVER\n  1\nAC1014\n  9\n$INSUNITS\n 70\n4\n  0\nENDSEC\n  0\nSECTION\n  2\nENTITIES\n{entities}  0\nENDSEC\n  0\nEOF\n");
    let path = std::env::temp_dir().join(format!("cnccraft-selftest-{}-{name}.dxf", std::process::id()));
    std::fs::write(&path, text).expect("a temporary file can be written");
    path
}

/// A DXF file (four loose lines that make a rectangle, a circle, one more line) is written to disk
/// and imported. It comes in as one group: a click on the circle picks all three shapes, "Gruppe
/// auflösen" is offered and "Gruppieren" is not (it is one group already).
/// A DXF with a rectangle, a circle and a line imported (as one group); returns their ids.
fn import_test_dxf(app: &mut App) -> Vec<Guid> {
    let entities = format!("{}  0\nCIRCLE\n  8\n0\n 10\n40\n 20\n100\n 30\n0.0\n 40\n10\n{}", dxf_rectangle([20.0, 150.0], [60.0, 170.0]), dxf_line([100.0, 160.0], [140.0, 160.0]));
    let path = write_dxf("gruppe", &entities);
    app.tool = DrawTool::Select;
    app.mode = super::ViewMode::TwoD;
    let before = app.doc.shapes.len();
    app.import_file(&path);
    let _ = std::fs::remove_file(&path);
    app.doc.shapes.iter().skip(before).map(|s| s.id).collect()
}

/// The test DXF imported, its group chosen.
fn imported_group_chosen(app: &mut App) {
    app.edit.selection = import_test_dxf(app);
}

/// The test DXF imported, chosen and its group dissolved.
fn imported_and_ungrouped(app: &mut App) {
    imported_group_chosen(app);
    app.ungroup_selection();
}

fn dxf_import_is_a_group(app: &mut App) -> (Vec<Event>, Check) {
    let before = app.doc.shapes.len();
    let ids = import_test_dxf(app);
    app.edit.selection.clear();
    // on the circle's left edge, where the import put it (into the middle of the view)
    let circle = app.doc.shapes.iter().skip(before).find(|s| matches!(s.shape, shape_edit::Shape::Circle(_))).and_then(|s| s.bounds());
    let at = app.to_screen(circle.map_or([30.0, 100.0], |(lo, hi)| [lo[0], (lo[1] + hi[1]) / 2.0]));
    let click = vec![
        Event::PointerMoved(at),
        Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::default() },
        Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::default() },
    ];
    let check: Check = Box::new(move |app| {
        let (mut picked, mut want) = (app.edit.selection.clone(), ids.clone());
        picked.sort();
        want.sort();
        let grouped = ids.iter().all(|id| app.doc.shapes.iter().find(|s| s.id == *id).is_some_and(|s| s.groups.len() == 1));
        let (group_on, ungroup_on) = (app.icon_state(super::Icon::Group).1, app.icon_state(super::Icon::Ungroup).1);
        let msg = format!("{} Formen importiert, alle in einer Gruppe: {grouped}, der Klick wählte {} davon, Gruppieren aktiv: {group_on}, Gruppe auflösen aktiv: {ungroup_on}", ids.len(), picked.len());
        if ids.len() == 3 && grouped && picked == want && !group_on && ungroup_on {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (click, check)
}

/// After ungrouping the import its three shapes are all still selected; a click on the circle (one
/// of the selected shapes) picks the circle alone, so each shape can be worked on by itself.
fn dxf_click_one_after_ungroup(app: &mut App) -> (Vec<Event>, Check) {
    let circle = app.edit.selection.iter().copied().find(|id| app.doc.shapes.iter().any(|s| s.id == *id && matches!(s.shape, Shape::Circle(_)))).expect("the import has a circle");
    // on the circle's left edge, where the import put it (into the middle of the view)
    let (lo, hi) = app.doc.shapes.iter().find(|s| s.id == circle).and_then(|s| s.bounds()).expect("a circle has bounds");
    let at = app.to_screen([lo[0], (lo[1] + hi[1]) / 2.0]);
    let click = vec![
        Event::PointerMoved(at),
        Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::default() },
        Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::default() },
    ];
    let check: Check = Box::new(move |app| {
        let msg = format!("gewählt: {:?} (der Kreis ist {circle})", app.edit.selection);
        if app.edit.selection == vec![circle] {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (click, check)
}

/// A file that comes in as one shape only (a rectangle of four lines) is a group of one: "Gruppe
/// auflösen" is offered, "Gruppieren" is not.
fn dxf_single_shape(app: &mut App) -> (Vec<Event>, Check) {
    let path = write_dxf("einzeln", &dxf_rectangle([200.0, 150.0], [240.0, 170.0]));
    app.tool = DrawTool::Select;
    let before = app.doc.shapes.len();
    app.import_file(&path);
    let _ = std::fs::remove_file(&path);
    let ids: Vec<Guid> = app.doc.shapes.iter().skip(before).map(|s| s.id).collect();
    let check: Check = Box::new(move |app| {
        let grouped = ids.iter().all(|id| app.doc.shapes.iter().find(|s| s.id == *id).is_some_and(|s| s.groups.len() == 1));
        let (group_on, ungroup_on) = (app.icon_state(super::Icon::Group).1, app.icon_state(super::Icon::Ungroup).1);
        let msg = format!("{} Form importiert, in einer Gruppe: {grouped}, gewählt: {}, Gruppieren aktiv: {group_on}, Gruppe auflösen aktiv: {ungroup_on}", ids.len(), app.edit.selection.len());
        if ids.len() == 1 && grouped && app.edit.selection == ids && !group_on && ungroup_on {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![], check)
}

/// Ungrouping the selected import: the three shapes lie loose again and can be grouped again.
fn dxf_ungroup(app: &mut App) -> (Vec<Event>, Check) {
    let ids = app.edit.selection.clone();
    app.ungroup_selection();
    let check: Check = Box::new(move |app| {
        let loose = ids.iter().all(|id| app.doc.shapes.iter().find(|s| s.id == *id).is_some_and(|s| s.groups.is_empty()));
        let (group_on, ungroup_on) = (app.icon_state(super::Icon::Group).1, app.icon_state(super::Icon::Ungroup).1);
        let msg = format!("{} Formen gewählt, alle ohne Gruppe: {loose}, Gruppieren aktiv: {group_on}, Gruppe auflösen aktiv: {ungroup_on}", app.edit.selection.len());
        // WHY: "Gruppe auflösen" is a click tool now (a group is clicked), so it is always on
        if ids.len() == 3 && loose && app.edit.selection.len() == 3 && group_on {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![], check)
}

/// The rectangle with both sizes tied to variables: dragging its right and top handles does
/// nothing (a constraint), while the shape stays selected.
fn vars_locked_drag(app: &mut App) -> (Vec<Event>, Check) {
    let id = rect_sized_by_vars(app, &[("hoehe", "50"), ("breite", "hoehe*2")], "breite", "hoehe");
    app.tool = DrawTool::Select;
    app.edit.selection = vec![id];
    app.edit.rotate_mode = false;
    let right = handle_screen(app, id, Handle::Right);
    let mut events = drag(right, Vec2::new(40.0, 0.0));
    let top = handle_screen(app, id, Handle::Top);
    events.extend(drag(top, Vec2::new(0.0, -40.0)));
    let check: Check = Box::new(move |app| {
        let Some(it) = app.doc.shapes.iter().find(|s| s.id == id) else { return Err("Rechteck fehlt".into()) };
        let (lo, hi) = it.bounds().unwrap_or_default();
        let msg = format!("Größe {:.1}×{:.1}, {} Bindungen, gesperrt: {:?}", hi[0] - lo[0], hi[1] - lo[1], own_distances(app, id).len(), app.edit.locked_axes(&app.doc.shapes));
        if near(hi[0] - lo[0], 100.0, 1e-6) && near(hi[1] - lo[1], 50.0, 1e-6) && own_distances(app, id).len() == 2 && app.edit.locked_axes(&app.doc.shapes) == (true, true) {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (events, check)
}

/// A fresh rectangle (centre 100/100, 20 × 10: lower-left corner 90/95) with the variables
/// `breite = 60` and `hoehe = 25`, its size fields open.
fn vars_typed(app: &mut App) -> (Vec<Event>, Check) {
    app.tool = DrawTool::Select;
    app.mode = super::ViewMode::TwoD;
    app.doc.vars.set("breite", "60");
    app.doc.vars.set("hoehe", "25");
    app.vars_dirty = true;
    app.refresh_vars();
    let id = app.add_shape(shape_edit::Rect::new([100.0, 100.0], 20.0, 10.0));
    app.edit.selection = vec![id];
    app.open_dims(id);
    app.selftest_rect = Some(id);
    // empty canvas below the material
    let click = app.to_screen([app.doc.job.width / 2.0, -20.0]);
    let check: Check = Box::new(move |app| {
        let Some(it) = app.doc.shapes.iter().find(|s| s.id == id) else { return Err("Rechteck fehlt".into()) };
        let (lo, hi) = it.bounds().unwrap_or_default();
        let msg = format!("{} Constraints, Ecke {:.1}/{:.1}, Größe {:.1}×{:.1}, Felder offen: {} {:?}", own_distances(app, id).len(), lo[0], lo[1], hi[0] - lo[0], hi[1] - lo[1], app.dims.is_some(), app.dims_texts());
        if own_distances(app, id).len() == 2 && near(lo[0], 90.0, 1e-6) && near(lo[1], 95.0, 1e-6) && near(hi[0] - lo[0], 60.0, 1e-6) && near(hi[1] - lo[1], 25.0, 1e-6) && app.dims.is_none() {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    // "br" + Tab takes "breite"; Tab goes on to the height; "ho" + Tab takes "hoehe"; a click
    // beside the shape takes both
    let events = vec![
        // two idle frames first, so the first field has the cursor before anything is typed
        Event::PointerMoved(click),
        Event::PointerMoved(click),
        Event::Text("br".into()),
        key(egui::Key::Tab),
        key(egui::Key::Tab),
        Event::Text("ho".into()),
        key(egui::Key::Tab),
        Event::PointerMoved(click),
        Event::PointerButton { pos: click, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::default() },
        Event::PointerButton { pos: click, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::default() },
    ];
    (events, check)
}

/// `hoehe` becomes 50 and `breite` a formula of it: the bound rectangle follows both, and its
/// lower-left corner does not move.
fn vars_changed(app: &mut App) -> (Vec<Event>, Check) {
    let id = rect_sized_by_vars(app, &[("breite", "60"), ("hoehe", "25")], "breite", "hoehe");
    app.doc.vars.set("hoehe", "50");
    app.doc.vars.set("breite", "hoehe*2");
    app.vars_dirty = true;
    let check: Check = Box::new(move |app| {
        let Some(it) = app.doc.shapes.iter().find(|s| s.id == id) else { return Err("Rechteck fehlt".into()) };
        let (lo, hi) = it.bounds().unwrap_or_default();
        let msg = format!("Ecke {:.1}/{:.1}, Größe {:.1}×{:.1}", lo[0], lo[1], hi[0] - lo[0], hi[1] - lo[1]);
        if near(lo[0], 90.0, 1e-6) && near(lo[1], 95.0, 1e-6) && near(hi[0] - lo[0], 100.0, 1e-6) && near(hi[1] - lo[1], 50.0, 1e-6) {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![], check)
}

/// Open the fields again and type a name that doesn't exist, then Enter: nothing is taken and the
/// fields stay open.
fn vars_invalid_stays_open(app: &mut App) -> (Vec<Event>, Check) {
    let id = rect_sized_by_vars(app, &[("hoehe", "50"), ("breite", "hoehe*2")], "breite", "hoehe");
    app.edit.selection = vec![id];
    app.open_dims(id);
    let check: Check = Box::new(move |app| {
        let Some(it) = app.doc.shapes.iter().find(|s| s.id == id) else { return Err("Rechteck fehlt".into()) };
        let (lo, hi) = it.bounds().unwrap_or_default();
        let msg = format!("Felder offen: {}, Breite {:.1}", app.dims.is_some(), hi[0] - lo[0]);
        if app.dims.is_some() && near(hi[0] - lo[0], 100.0, 1e-6) {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    let idle = app.to_screen([app.doc.job.width / 2.0, -20.0]);
    (vec![Event::PointerMoved(idle), Event::PointerMoved(idle), Event::Text("nope".into()), key(egui::Key::Enter)], check)
}

/// `hoehe` is renamed to `h` the way the dialog does it (name changed, event queued): the shape's
/// binding and the variable `breite` that used it now say `h`, and a new value for `h` still
/// reaches the shape.
fn vars_renamed(app: &mut App) -> (Vec<Event>, Check) {
    let id = rect_sized_by_vars(app, &[("hoehe", "50"), ("breite", "hoehe*2")], "breite", "hoehe");
    let i = app.doc.vars.list.iter().position(|v| v.name == "hoehe").expect("made above");
    app.doc.vars.list[i].name = "h".into();
    app.vars_committed = app.doc.vars.list.iter().map(|v| v.name.clone()).collect();
    app.var_events.push(shape_edit::VarEvent::Renamed { from: "hoehe".into(), to: "h".into() });
    app.doc.vars.set("h", "40");
    app.vars_dirty = true;
    let check: Check = Box::new(move |app| {
        let Some(it) = app.doc.shapes.iter().find(|s| s.id == id) else { return Err("Rechteck fehlt".into()) };
        let (lo, hi) = it.bounds().unwrap_or_default();
        let breite = app.doc.vars.list.iter().find(|v| v.name == "breite").map(|v| v.expr.clone()).unwrap_or_default();
let exprs: Vec<String> = own_distances(app, id).iter().map(|c| c.expr.clone()).collect();
        let msg = format!("Constraints {exprs:?}, breite = {breite}, Größe {:.1}×{:.1}", hi[0] - lo[0], hi[1] - lo[1]);
        let uses_new = exprs.iter().any(|e| e == "h") && !exprs.iter().any(|e| e.contains("hoehe"));
        if uses_new && breite == "h*2" && near(hi[0] - lo[0], 80.0, 1e-6) && near(hi[1] - lo[1], 40.0, 1e-6) {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![], check)
}

/// Deleting `h` releases the sizes bound to it: they keep their value but are plain numbers.
fn vars_deleted(app: &mut App) -> (Vec<Event>, Check) {
    let id = rect_sized_by_vars(app, &[("h", "40"), ("breite", "h*2")], "breite", "h");
    let i = app.doc.vars.list.iter().position(|v| v.name == "h").expect("made above");
    app.doc.vars.list.remove(i);
    app.var_events.push(shape_edit::VarEvent::Removed(app.vars_committed.remove(i)));
    app.vars_dirty = true;
    let check: Check = Box::new(move |app| {
        let Some(it) = app.doc.shapes.iter().find(|s| s.id == id) else { return Err("Rechteck fehlt".into()) };
        let (lo, hi) = it.bounds().unwrap_or_default();
let heights = own_distances(app, id).iter().filter(|c| shape_edit::constraints::size_dim(it, c) == Some(Dim::Height)).count();
        let msg = format!("Höhen-Constraints {heights}, Größe {:.1}×{:.1}", hi[0] - lo[0], hi[1] - lo[1]);
        // height was held by h only: free now; width by breite (= h*2, now an error): still there
        if heights == 0 && near(hi[1] - lo[1], 40.0, 1e-6) {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![], check)
}

/// "Maße anzeigen" on, a fresh rectangle selected: its two values are drawn as clickable labels.
/// A 30×20 rectangle, chosen, with its values shown: what the value-label stages aim at.
fn rect_with_dims(app: &mut App) {
    let id = app.add_shape(shape_edit::Rect::new([150.0, 60.0], 30.0, 20.0));
    app.selftest_rect = Some(id);
    app.tool = DrawTool::Select;
    app.edit.selection = vec![id];
    app.show_dims = true;
    app.recompute_all();
}

/// As [`rect_with_dims`], its width typed as 45 (a length constraint, as made with D).
fn rect_with_typed_width(app: &mut App) {
    rect_with_dims(app);
    let idx = app.doc.shapes.len() - 1;
    app.set_dimension(idx, Dim::Width, 45.0, Some("45".into()));
    app.recompute_all();
}

fn dims_shown(app: &mut App) -> (Vec<Event>, Check) {
    let id = app.add_shape(shape_edit::Rect::new([150.0, 60.0], 30.0, 20.0));
    app.selftest_rect = Some(id);
    app.tool = DrawTool::Select;
    app.edit.selection = vec![id];
    app.show_dims = true;
    let check: Check = Box::new(move |app| {
        let n = app.dim_labels.iter().filter(|(i, _, _)| *i == id).count();
        let msg = format!("{n} Werte gezeichnet");
        if n == 2 {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![], check)
}

/// Hold on the drawn width: the fields open with the cursor in it, the typed value is taken by Enter.
fn dims_label_click(app: &mut App) -> (Vec<Event>, Check) {
    let id = app.selftest_rect.expect("made by rect_with_dims");
    let Some((_, _, r)) = app.dim_labels.iter().find(|(i, d, _)| *i == id && *d == Dim::Width).cloned() else { return (vec![], Box::new(|_| Err("kein Wertfeld gezeichnet".into()))) };
    let at = r.center();
    let check: Check = Box::new(move |app| {
        let Some(it) = app.doc.shapes.iter().find(|s| s.id == id) else { return Err("Rechteck fehlt".into()) };
        let (lo, hi) = it.bounds().unwrap_or_default();
        let msg = format!("Breite {:.2}, Höhe {:.2}, Felder offen: {}", hi[0] - lo[0], hi[1] - lo[1], app.dims.is_some());
        if near(hi[0] - lo[0], 45.0, 1e-6) && near(hi[1] - lo[1], 20.0, 1e-6) && app.dims.is_none() {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    let mut events = vec![Event::PointerMoved(at), Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::default() }];
    // held still for about two thirds of a second (the clock runs 60 frames a second here)
    events.extend((0..40).map(|_| Event::PointerMoved(at)));
    events.extend([Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::default() }, Event::Text("45".into()), key(egui::Key::Enter)]);
    (events, check)
}

/// A quick click on the drawn width opens nothing: a value is only changed by holding on it.
fn dims_label_quick_click(app: &mut App) -> (Vec<Event>, Check) {
    let id = app.selftest_rect.expect("made by rect_with_dims");
    let Some((_, _, r)) = app.dim_labels.iter().find(|(i, d, _)| *i == id && *d == Dim::Width).cloned() else { return (vec![], Box::new(|_| Err("kein Wertfeld gezeichnet".into()))) };
    let at = r.center();
    let check: Check = Box::new(|app| {
        let msg = format!("Felder offen: {}", app.dims.is_some());
        if app.dims.is_none() {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    let events = vec![
        Event::PointerMoved(at),
        Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::default() },
        Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::default() },
    ];
    (events, check)
}

/// The width typed in the previous stage is now a constraint of that edge (bound as text "45").
fn typed_size_is_a_constraint(app: &mut App) -> (Vec<Event>, Check) {
    let id = app.selftest_rect.expect("made by rect_with_dims");
    // the width typed on its label, with the gesture of `dims_label_click`
    let (events, _) = dims_label_click(app);
    let check: Check = Box::new(move |app| {
        let Some(it) = app.doc.shapes.iter().find(|s| s.id == id) else { return Err("Rechteck fehlt".into()) };
        let own: Vec<(Option<Dim>, String)> = own_distances(app, id).iter().map(|c| (shape_edit::constraints::size_dim(it, c), c.expr.clone())).collect();
        let msg = format!("Constraints {own:?}, Bindungen {:?}", it.bound);
        let width = own.iter().any(|(d, e)| *d == Some(Dim::Width) && e == "45");
        let height = own.iter().any(|(d, _)| *d == Some(Dim::Height));
        if width && !height {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (events, check)
}

/// Click the shown width (it is a distance constraint now) and press Delete: the constraint goes, the
/// width stays.
fn delete_length_constraint(app: &mut App) -> (Vec<Event>, Check) {
    let id = app.selftest_rect.expect("made by rect_with_dims");
    let Some(it) = app.doc.shapes.iter().find(|s| s.id == id) else { return (vec![], Box::new(|_| Err("Rechteck fehlt".into()))) };
    let index = app.doc.cons.distances.iter().position(|c| shape_edit::constraints::size_dim(it, c) == Some(Dim::Width));
    let Some((_, r)) = index.and_then(|i| app.distance_labels.iter().find(|(n, _)| *n == i).cloned()) else { return (vec![], Box::new(|_| Err("kein Wertfeld gezeichnet".into()))) };
    let at = r.center();
    let check: Check = Box::new(move |app| {
        let Some(it) = app.doc.shapes.iter().find(|s| s.id == id) else { return Err("Rechteck fehlt".into()) };
        let (lo, hi) = it.bounds().unwrap_or_default();
        let widths = own_distances(app, id).iter().filter(|c| shape_edit::constraints::size_dim(it, c) == Some(Dim::Width)).count();
        let msg = format!("Breiten-Constraints {widths}, Breite {:.2}, Auswahl {}", hi[0] - lo[0], app.selected_constraint.is_some());
        if widths == 0 && near(hi[0] - lo[0], 45.0, 1e-6) && app.selected_constraint.is_none() {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    let events = vec![
        Event::PointerMoved(at),
        Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::default() },
        Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::default() },
        Event::PointerMoved(Pos2::new(5.0, 5.0)),
        key(egui::Key::Delete),
    ];
    (events, check)
}

/// A new rectangle's fields taken over with Enter and nothing typed: plain values, no constraint.
fn accept_untouched_values(app: &mut App) -> (Vec<Event>, Check) {
    app.dim_mode = None;
    app.tool = DrawTool::Select;
    let id = app.add_shape(shape_edit::Rect::new([60.0, 170.0], 30.0, 15.0));
    app.edit.selection = vec![id];
    app.open_dims(id);
    let check: Check = Box::new(move |app| {
        let Some(it) = app.doc.shapes.iter().find(|s| s.id == id) else { return Err("Rechteck fehlt".into()) };
        let msg = format!("Bindungen {:?}, Felder offen: {}", it.bound, app.dims.is_some());
        if it.bound.is_empty() && app.dims.is_none() {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![Event::PointerMoved(Pos2::new(5.0, 5.0)), Event::PointerMoved(Pos2::new(5.0, 5.0)), key(egui::Key::Enter)], check)
}

/// Press on the drawn distance and drag it 40 px down: the dimension line moves with it and the
/// value does not open.
fn distance_label_drag(app: &mut App) -> (Vec<Event>, Check) {
    let Some((_, r)) = app.distance_labels.first().cloned() else { return (vec![], Box::new(|_| Err("kein Abstand gezeichnet".into()))) };
    let before = app.doc.cons.distances[0].place;
    let at = r.center();
    let check: Check = Box::new(move |app| {
        let now = app.doc.cons.distances[0].place;
        let msg = format!("Platz vorher {:.1}/{:.1}, jetzt {:.1}/{:.1}, Feld offen: {}", before[0], before[1], now[0], now[1], app.distance_edit.is_some());
        if (now[1] - before[1]).abs() > 5.0 && app.distance_edit.is_none() {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (drag(at, Vec2::new(0.0, 40.0)), check)
}

/// After the drag above: one undo puts the dimension back, the shapes stay as they are.
fn distance_label_drag_undoes(app: &mut App) -> (Vec<Event>, Check) {
    let Some((_, r)) = app.distance_labels.first().cloned() else { return (vec![], Box::new(|_| Err("kein Abstand gezeichnet".into()))) };
    let Some(before) = app.doc.cons.distances.first().map(|c| c.place) else { return (vec![], Box::new(|_| Err("kein Abstand".into()))) };
    let shapes = app.doc.shapes.len();
    // the value dragged 40 points down, then ⌘Z
    let mut events = drag(r.center(), Vec2::new(0.0, 40.0));
    events.push(Event::Key { key: egui::Key::Z, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::COMMAND });
    let check: Check = Box::new(move |app| {
        let Some(now) = app.doc.cons.distances.first().map(|c| c.place) else { return Err("Abstand fehlt nach dem Undo".into()) };
        let msg = format!("Platz vorher {:.1}/{:.1}, nach Ziehen und Undo {:.1}/{:.1}, Formen {shapes} → {}", before[0], before[1], now[0], now[1], app.doc.shapes.len());
        if near(now[0], before[0], 1e-6) && near(now[1], before[1], 1e-6) && app.doc.shapes.len() == shapes { Ok(msg) } else { Err(msg) }
    });
    (events, check)
}

/// With the switch on and no shape chosen the dimension shows as a faint line without its value;
/// dragging the line moves the dimension just the same.
fn distance_line_drag(app: &mut App) -> (Vec<Event>, Check) {
    // the middle of the first dimension line on the screen
    let mut items = app.doc.shapes.clone();
    items.push(shape_edit::constraints::plate_item(app.doc.job.width, app.doc.job.height));
    let Some(c) = app.doc.cons.distances.first().cloned() else { return (vec![], Box::new(|_| Err("kein Abstand vorhanden".into()))) };
    let Some(m) = c.measure(&items) else { return (vec![], Box::new(|_| Err("Abstand nicht messbar".into()))) };
    let n = [-m.dir[1], m.dir[0]];
    let place = c.place_world(&m);
    let off = |p: shape_edit::Pt| {
        let t = (place[0] - p[0]) * n[0] + (place[1] - p[1]) * n[1];
        [p[0] + n[0] * t, p[1] + n[1] * t]
    };
    let (ta, tb) = (app.to_screen(off(m.a)), app.to_screen(off(m.b)));
    let middle = ta + (tb - ta) / 2.0;
    app.cancel_dim_mode();
    app.cancel_align_mode();
    app.tool = DrawTool::Select;
    app.show_dims = true;
    app.edit.selection.clear();
    let places_before: Vec<[f64; 2]> = app.doc.cons.distances.iter().map(|c| c.place).collect();
    let shapes_before: Vec<_> = app.doc.shapes.iter().map(|s| s.bounds()).collect();
    let check: Check = Box::new(move |app| {
        let moved = app.doc.cons.distances.iter().zip(&places_before).filter(|(c, b)| (c.place[1] - b[1]).abs() > 5.0).count();
        let shapes_now: Vec<_> = app.doc.shapes.iter().map(|s| s.bounds()).collect();
        let msg = format!("{moved} Maß(e) verschoben, Formen blieben: {}, Linien ohne Wert: {}", shapes_now == shapes_before, app.distance_lines.len());
        // only a dimension moved, not a shape it hangs on
        if moved >= 1 && shapes_now == shapes_before && app.distance_edit.is_none() {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    // two idle frames first, so the dimension is drawn without its value when the drag starts
    let idle = middle + Vec2::new(0.0, 160.0);
    let mut events = vec![Event::PointerMoved(idle), Event::PointerMoved(idle + Vec2::new(1.0, 0.0))];
    events.extend(drag(middle, Vec2::new(0.0, 40.0)));
    (events, check)
}

/// A chosen shape shows its size as a dimension line; pulling the line (or its value) moves the
/// line away from the shape, the shape stays.
fn shape_dim_line_drag(app: &mut App) -> (Vec<Event>, Check) {
    app.cancel_dim_mode();
    app.cancel_align_mode();
    app.tool = DrawTool::Select;
    app.show_dims = true;
    let id = app.add_shape(shape_edit::Circle::new([60.0, 40.0], 12.0));
    app.edit.selection = vec![id];
    let Some(line) = app.doc.shapes.iter().find(|s| s.id == id).and_then(|s| s.shape.decoration().into_iter().next()) else { return (vec![], Box::new(|_| Err("keine Maßlinie".into()))) };
    let out = app.dim_out(&line);
    let (a, b) = (app.to_screen(line.from), app.to_screen(line.to));
    // the line itself, a little beside its middle (the value sits on the middle)
    let on_line = a + (b - a) * 0.2 + out * 16.0;
    let bounds_before = app.doc.shapes.iter().find(|s| s.id == id).and_then(|s| s.bounds());
    let check: Check = Box::new(move |app| {
        let it = app.doc.shapes.iter().find(|s| s.id == id);
        let pulled = it.map_or(0.0, |s| s.dim_offsets.iter().map(|(_, e)| *e).sum::<f64>());
        let same = it.and_then(|s| s.bounds()) == bounds_before;
        let msg = format!("Maßlinie um {pulled:.1} mm herausgezogen, Form blieb: {same}");
        if pulled > 3.0 && same {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    let idle = on_line + Vec2::new(0.0, 160.0);
    let mut events = vec![Event::PointerMoved(idle), Event::PointerMoved(idle + Vec2::new(1.0, 0.0))];
    events.extend(drag(on_line, out * 40.0));
    (events, check)
}

/// With the speed slider in its middle (1×) the simulation takes as long as the milling does: the
/// seconds the screen gives it add up to the machine time of the toolpaths, shown in the list.
fn simulation_in_real_time(app: &mut App) -> (Vec<Event>, Check) {
    app.sim_rate = 1.0;
    app.preview_scope = super::PreviewScope::Visible;
    app.start_preview(true);
    let expected: f64 = app.preview_indices().iter().map(|&i| app.doc.toolpaths[i].stats().minutes * 60.0).sum();
    let (mut screen_seconds, dt) = (0.0, 0.2);
    while app.sim.as_ref().is_some_and(|s| s.anim.is_some()) && screen_seconds < 1.0e5 {
        app.step_animation(dt);
        screen_seconds += dt;
    }
    app.sim = None;
    let check: Check = Box::new(move |_| {
        let msg = format!("Bildschirmzeit {screen_seconds:.1} s, Fräszeit {expected:.1} s");
        if expected > 10.0 && (screen_seconds - expected).abs() <= 2.0 * dt {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![], check)
}

/// Two fresh rectangles; D, a click on the first one's upper-right corner and on the second one's
/// lower-left corner, a click above them (horizontal), 25 and Enter.
fn distance_by_mouse(app: &mut App) -> (Vec<Event>, Check) {
    // D from another tool goes back to selecting
    app.tool = DrawTool::Rect;
    app.show_dims = true;
    let a = app.add_shape(shape_edit::Rect::new([230.0, 150.0], 20.0, 20.0));
    let b = app.add_shape(shape_edit::Rect::new([270.0, 150.0], 20.0, 20.0));
    app.selftest_pair = Some((a, b));
    app.edit.selection.clear();
    let click = |p: Pos2| {
        [Event::PointerMoved(p), Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::default() }, Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::default() }]
    };
    let mut events = vec![key(egui::Key::D)];
    events.extend(click(app.to_screen([240.0, 160.0])));
    events.extend(click(app.to_screen([260.0, 140.0])));
    // above, between the two x: horizontal
    events.push(Event::PointerMoved(app.to_screen([250.0, 185.0])));
    events.extend(click(app.to_screen([250.0, 185.0])));
    events.push(Event::Text("25".into()));
    events.push(key(egui::Key::Enter));
    let check: Check = Box::new(move |app| {
        let ll = |id: Guid| app.doc.shapes.iter().find(|s| s.id == id).and_then(|s| s.bounds()).map(|(lo, _)| lo);
        let ur = |id: Guid| app.doc.shapes.iter().find(|s| s.id == id).and_then(|s| s.bounds()).map(|(_, hi)| hi);
        let (Some(la), Some(ua), Some(lb)) = (ll(a), ur(a), ll(b)) else { return Err("Rechtecke fehlen".into()) };
        let msg = format!("{} Abstand(e), Lücke {:.2}, Höhe unten gleich: {}, Modus an: {}, Werkzeug Auswählen: {}", app.doc.cons.distances.len(), lb[0] - ua[0], near(lb[1], la[1], 1e-9), app.dim_mode.is_some(), app.tool == DrawTool::Select);
        if app.tool == DrawTool::Select && app.doc.cons.distances.iter().filter(|c| c.from.shape() != c.to.shape()).count() == 1 && near(lb[0] - ua[0], 25.0, 1e-9) && near(la[0], 220.0, 1e-9) && near(lb[1], 140.0, 1e-9) && app.distance_edit.is_none() {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (events, check)
}

/// The first rectangle is moved by 10: the second keeps its 25 to it.
/// Two 20×20 squares 25 apart (A lower-left 220/140, B 265/140), held by a horizontal distance
/// from A's upper-right to B's lower-left corner as D would make it; values shown, A chosen.
fn dimensioned_pair(app: &mut App) {
    app.tool = DrawTool::Select;
    app.show_dims = true;
    let a = app.add_shape(shape_edit::Rect::new([230.0, 150.0], 20.0, 20.0));
    let b = app.add_shape(shape_edit::Rect::new([275.0, 150.0], 20.0, 20.0));
    app.selftest_pair = Some((a, b));
    // A chosen: its distance is drawn in full (value and all), as the stages aim at it
    app.edit.selection = vec![a];
    let mut items = app.doc.shapes.clone();
    items.push(shape_edit::constraints::plate_item(app.doc.job.width, app.doc.job.height));
    let from = shape_edit::constraints::pick(&items, [240.0, 160.0], 0.5).expect("A's upper-right corner");
    let to = shape_edit::constraints::pick(&items, [265.0, 140.0], 0.5).expect("B's lower-left corner");
    app.doc.cons.distances.push(shape_edit::Distance { from, to, axis: shape_edit::Axis::Horizontal, expr: "25".into(), place: [252.5, 185.0], offset: None });
    app.apply_constraints();
    app.recompute_all();
}

/// As [`dimensioned_pair`], with nothing chosen: the dimension shows slim, without its value.
fn dimensioned_pair_unchosen(app: &mut App) {
    dimensioned_pair(app);
    app.edit.selection.clear();
}

fn distance_follows(app: &mut App) -> (Vec<Event>, Check) {
    let (a, b) = app.selftest_pair.expect("made by dimensioned_pair");
    // where the dimension line of the A-to-B distance is now, in the world
    let world_place = move |app: &App| {
        let mut items = app.doc.shapes.clone();
        items.push(shape_edit::constraints::plate_item(app.doc.job.width, app.doc.job.height));
        let c = app.doc.cons.distances.iter().find(|c| c.from.shape() == a && c.to.shape() == b)?;
        let m = c.measure(&items)?;
        Some(c.place_world(&m))
    };
    let before = world_place(app);
    if let Some(it) = app.doc.shapes.iter_mut().find(|s| s.id == a) {
        *it = it.translated(10.0, 0.0);
    }
    let check: Check = Box::new(move |app| {
        let ll = |id: Guid| app.doc.shapes.iter().find(|s| s.id == id).and_then(|s| s.bounds()).map(|(lo, _)| lo);
        let ur = |id: Guid| app.doc.shapes.iter().find(|s| s.id == id).and_then(|s| s.bounds()).map(|(_, hi)| hi);
        let (Some(ua), Some(lb)) = (ur(a), ll(b)) else { return Err("Rechtecke fehlen".into()) };
        // the dimension line went along with the shapes (10 mm right), it didn't stay where it was
        let after = world_place(app);
        let along = matches!((before, after), (Some(p), Some(q)) if near(q[0] - p[0], 10.0, 1e-6) && near(q[1], p[1], 1e-6));
        let msg = format!("Lücke {:.2}, zweite Form links unten bei {:.1}, Maßlinie {before:?} → {after:?}", lb[0] - ua[0], lb[0]);
        if near(lb[0] - ua[0], 25.0, 1e-9) && near(lb[0], 275.0, 1e-9) && along {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![], check)
}

/// The first rectangle's lower-left corner and the plate's left edge: 200 from the plate (the plate
/// is the reference however the two are picked).
fn distance_to_plate(app: &mut App) -> (Vec<Event>, Check) {
    let (a, _) = app.selftest_pair.expect("made by dimensioned_pair");
    let click = |p: Pos2| {
        [Event::PointerMoved(p), Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::default() }, Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::default() }]
    };
    // D, then A's lower-left corner; the plate's left edge: x 0, y 100
    let mut events = vec![key(egui::Key::D)];
    events.extend(click(app.to_screen([220.0, 140.0])));
    events.extend(click(app.to_screen([0.0, 100.0])));
    events.push(Event::PointerMoved(app.to_screen([100.0, 160.0])));
    events.extend(click(app.to_screen([100.0, 160.0])));
    events.push(Event::Text("200".into()));
    events.push(key(egui::Key::Enter));
    let check: Check = Box::new(move |app| {
        let Some((lo, _)) = app.doc.shapes.iter().find(|s| s.id == a).and_then(|s| s.bounds()) else { return Err("Rechteck fehlt".into()) };
        let msg = format!("{} Abstände, linke Seite bei x = {:.2}", app.doc.cons.distances.len(), lo[0]);
        if app.doc.cons.distances.iter().filter(|c| c.from.shape() != c.to.shape()).count() == 2 && near(lo[0], 200.0, 1e-9) {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (events, check)
}

/// L, then C, then R: the last one chosen is the rectangle tool.
fn tool_keys(app: &mut App) -> (Vec<Event>, Check) {
    let check: Check = Box::new(|app| {
        // the rectangle tool draws its own cursor over the drawing
        let drawn = app.custom_cursor_badge.is_some();
        let msg = format!("Werkzeug: {}, eigener Cursor: {drawn}", app.tool.tip());
        if app.tool == DrawTool::Rect && drawn {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    // over the middle of the material, so the cursor is drawn
    let at = app.to_screen([app.doc.job.width / 2.0, app.doc.job.height / 2.0]);
    (vec![key(egui::Key::L), key(egui::Key::C), key(egui::Key::R), Event::PointerMoved(at), Event::PointerMoved(at)], check)
}

fn tool_keys_back(_app: &mut App) -> (Vec<Event>, Check) {
    let check: Check = Box::new(|app| {
        let msg = format!("Werkzeug: {}", app.tool.tip());
        if app.tool == DrawTool::Select {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![key(egui::Key::S)], check)
}

/// A fresh rectangle: its lower-left and lower-right corner, placed above, 50 typed: the width
/// grows from the first corner.
fn distance_same_shape(app: &mut App) -> (Vec<Event>, Check) {
    let id = app.add_shape(shape_edit::Rect::new([150.0, 30.0], 20.0, 10.0));
    app.selftest_rect = Some(id);
    app.recompute_all();
    let click = |p: Pos2| {
        [Event::PointerMoved(p), Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::default() }, Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::default() }]
    };
    let mut events = vec![key(egui::Key::D)];
    events.extend(click(app.to_screen([140.0, 25.0])));
    events.extend(click(app.to_screen([160.0, 25.0])));
    events.push(Event::PointerMoved(app.to_screen([150.0, 50.0])));
    events.extend(click(app.to_screen([150.0, 50.0])));
    events.push(Event::Text("50".into()));
    events.push(key(egui::Key::Enter));
    let check: Check = Box::new(move |app| {
        let Some((lo, hi)) = app.doc.shapes.iter().find(|s| s.id == id).and_then(|s| s.bounds()) else { return Err("Rechteck fehlt".into()) };
        let msg = format!("{} Abstände, Breite {:.2}, Höhe {:.2}, links bei {:.2}", app.doc.cons.distances.len(), hi[0] - lo[0], hi[1] - lo[1], lo[0]);
        if near(hi[0] - lo[0], 50.0, 1e-9) && near(hi[1] - lo[1], 10.0, 1e-9) && near(lo[0], 140.0, 1e-9) {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (events, check)
}

/// The same rectangle's bottom side, then an empty place: that side's length, 60 typed.
fn distance_line_length(app: &mut App) -> (Vec<Event>, Check) {
    // a 20×10 rectangle; D, then its bottom edge alone
    let id = app.add_shape(shape_edit::Rect::new([150.0, 30.0], 20.0, 10.0));
    app.recompute_all();
    let click = |p: Pos2| {
        [Event::PointerMoved(p), Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::default() }, Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::default() }]
    };
    let mut events = vec![key(egui::Key::D)];
    events.extend(click(app.to_screen([150.0, 25.0])));
    // an empty place above the prompt bar at the bottom edge (which would catch the click)
    let mut items = app.doc.shapes.clone();
    items.push(shape_edit::constraints::plate_item(app.doc.job.width, app.doc.job.height));
    let tol = 11.0 / app.zoom as f64;
    let empty = (0..40).flat_map(|r| (0..24).map(move |c| [20.0 + c as f64 * 11.0, 15.0 + r as f64 * 4.5])).find(|p| shape_edit::constraints::pick(&items, *p, tol).is_none() && app.to_screen(*p).y < 678.0);
    let Some(empty) = empty else {
        let why: Vec<String> = [(150.0, 15.0), (120.0, 15.0)].iter().map(|(x, y)| format!("{:?} -> {:?} y {:.0}", [*x, *y], shape_edit::constraints::pick(&items, [*x, *y], tol), app.to_screen([*x, *y]).y)).collect();
        return (vec![], Box::new(move |_| Err(format!("kein freier Platz: {why:?}, zoom {}", 1))));
    };
    events.extend(click(app.to_screen(empty)));
    events.push(Event::Text("60".into()));
    events.push(key(egui::Key::Enter));
    let check: Check = Box::new(move |app| {
        let Some((lo, hi)) = app.doc.shapes.iter().find(|s| s.id == id).and_then(|s| s.bounds()) else { return Err("Rechteck fehlt".into()) };
        let msg = format!("{} Abstände {:?}, Breite {:.2}, Feld: {}", app.doc.cons.distances.len(), app.doc.cons.distances.iter().map(|c| (c.from, c.to, c.expr.clone())).collect::<Vec<_>>(), hi[0] - lo[0], app.distance_edit.is_some());
        if near(hi[0] - lo[0], 60.0, 1e-9) {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (events, check)
}

/// A rectangle 260 from the plate's left edge (the edge and its lower-left corner): dragging it up
/// by 20 mm must work, only the distance sideways is held.
/// A 20×20 rectangle held 260 from the plate's left edge (the edge to its lower-left corner).
fn plate_held_rect(app: &mut App) {
    app.tool = DrawTool::Select;
    app.show_dims = false;
    let id = app.add_shape(shape_edit::Rect::new([270.0, 60.0], 20.0, 20.0));
    app.selftest_rect = Some(id);
    app.edit.selection.clear();
    app.doc.cons.distances.push(shape_edit::Distance { from: shape_edit::Anchor::Edge(shape_edit::constraints::PLATE, 3), to: shape_edit::Anchor::Point(id, 0), axis: shape_edit::Axis::Aligned, expr: "260".into(), place: [130.0, 30.0], offset: None });
    app.apply_constraints();
    app.recompute_all();
}

fn plate_constraint_drag_vertical(app: &mut App) -> (Vec<Event>, Check) {
    let id = app.selftest_rect.expect("made by plate_held_rect");
    let top = app.to_screen([270.0, 70.0]);
    let check: Check = Box::new(move |app| {
        let Some((lo, hi)) = app.doc.shapes.iter().find(|s| s.id == id).and_then(|s| s.bounds()) else { return Err("Rechteck fehlt".into()) };
        let msg = format!("unten links {:.2}/{:.2}, Größe {:.2}×{:.2}", lo[0], lo[1], hi[0] - lo[0], hi[1] - lo[1]);
        if near(lo[0], 260.0, 1e-6) && near(lo[1], 70.0, 0.5) {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (drag(top, Vec2::new(0.0, -20.0 * app.zoom)), check)
}

/// The same rectangle: its top handle pulled up by 10 mm makes it taller.
fn plate_constraint_resize_height(app: &mut App) -> (Vec<Event>, Check) {
    let id = app.selftest_rect.expect("made by plate_held_rect");
    app.edit.selection = vec![id];
    let top = handle_screen(app, id, Handle::Top);
    let check: Check = Box::new(move |app| {
        let Some((lo, hi)) = app.doc.shapes.iter().find(|s| s.id == id).and_then(|s| s.bounds()) else { return Err("Rechteck fehlt".into()) };
        let msg = format!("unten links {:.2}/{:.2}, Größe {:.2}×{:.2}", lo[0], lo[1], hi[0] - lo[0], hi[1] - lo[1]);
        if near(lo[0], 260.0, 1e-6) && near(hi[1] - lo[1], 30.0, 0.5) {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (drag(top, Vec2::new(0.0, -10.0 * app.zoom)), check)
}

/// In the dimension mode, with Shift held (a capital S): back to the select tool, mode over.
fn capital_s_leaves_dimension_mode(app: &mut App) -> (Vec<Event>, Check) {
    app.dim_mode = None;
    app.toggle_dim_mode();
    app.distance_edit = None;
    let check: Check = Box::new(|app| {
        let msg = format!("Modus an: {}, Werkzeug: {}", app.dim_mode.is_some(), app.tool.tip());
        if app.dim_mode.is_none() && app.tool == DrawTool::Select {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![Event::Key { key: egui::Key::S, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::SHIFT }], check)
}

/// "Neue Variable": the dialog opens with the name selected, so typing replaces it; the expression
/// is changed, OK (Enter) puts the variable into the document.
fn new_variable_focus(app: &mut App) -> (Vec<Event>, Check) {
    app.vars_open = true;
    app.open_new_variable();
    let check: Check = Box::new(|app| {
        let last = app.doc.vars.list.last().map(|v| (v.name.clone(), v.expr.clone()));
        let msg = format!("letzte Variable {last:?}, Dialog offen: {}", app.new_var.is_some());
        if last == Some(("neuername".to_string(), "10".to_string())) && app.new_var.is_none() {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    // a few quiet frames for the dialog to be drawn and take the cursor, then the name is typed
    let mut events: Vec<Event> = (0..6).map(|_| Event::PointerMoved(Pos2::new(5.0, 5.0))).collect();
    events.push(Event::Text("neuername".into()));
    events.push(key(egui::Key::Enter));
    (events, check)
}

/// The expression of a new variable completes the names that exist: "pl" offers platte_b, platte_l
/// and platte_d; Enter takes the first, the next Enter is OK.
fn new_variable_autocomplete(app: &mut App) -> (Vec<Event>, Check) {
    app.vars_open = true;
    app.open_new_variable();
    let quiet = |n: usize| (0..n).map(|_| Event::PointerMoved(Pos2::new(5.0, 5.0)));
    let mut events: Vec<Event> = quiet(6).collect();
    events.push(Event::Text("kurz".into()));
    events.push(key(egui::Key::Tab));
    events.extend(quiet(4));
    events.push(Event::Text("pl".into()));
    events.extend(quiet(4));
    events.push(key(egui::Key::Enter));
    events.extend(quiet(4));
    events.push(key(egui::Key::Enter));
    let check: Check = Box::new(|app| {
        let last = app.doc.vars.list.last().map(|v| (v.name.clone(), v.expr.clone()));
        let nv = app.new_var.as_ref().map(|n| (n.name.clone(), n.expr.clone(), n.input.popup.len(), n.input.sel));
        let msg = format!("letzte Variable {last:?}, Dialog {nv:?}");
        if last == Some(("kurz".to_string(), "platte_b".to_string())) && app.new_var.is_none() {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (events, check)
}

/// The value field of a distance constraint completes variables, as the size fields do: "plat" and
/// Enter take `platte_b`, the next Enter sets the constraint; then the same with Tab.
fn distance_value_autocomplete(app: &mut App) -> (Vec<Event>, Check) {
    // the two rectangles this dimensions: reuse the earlier pair if it is still there, else make a
    // fresh pair (an earlier feature's reset may have cleared the old one)
    let (a, b) = match app.selftest_pair.filter(|(a, b)| app.doc.shapes.iter().any(|s| s.id == *a) && app.doc.shapes.iter().any(|s| s.id == *b)) {
        Some(pair) => pair,
        None => {
            let a = app.add_shape(shape_edit::Rect::new([230.0, 150.0], 20.0, 20.0));
            let b = app.add_shape(shape_edit::Rect::new([270.0, 150.0], 20.0, 20.0));
            app.selftest_pair = Some((a, b));
            (a, b)
        }
    };
    let before = app.doc.cons.distances.len();
    app.dim_mode = None;
    let draft = shape_edit::Distance { from: shape_edit::Anchor::Point(a, 1), to: shape_edit::Anchor::Point(b, 0), axis: shape_edit::Axis::Horizontal, expr: String::new(), place: [250.0, 190.0], offset: None };
    app.open_distance_edit(draft, "");
    let quiet = |n: usize| (0..n).map(|_| Event::PointerMoved(Pos2::new(5.0, 5.0)));
    let mut events: Vec<Event> = quiet(6).collect();
    events.push(Event::Text("plat".into()));
    events.extend(quiet(4));
    events.push(key(egui::Key::Enter));
    events.extend(quiet(4));
    events.push(key(egui::Key::Enter));
    let check: Check = Box::new(move |app| {
        let exprs: Vec<String> = app.doc.cons.distances.iter().map(|c| c.expr.clone()).collect();
        let msg = format!("{} Abstände (vorher {before}), Ausdrücke {exprs:?}, Feld offen: {}", app.doc.cons.distances.len(), app.distance_edit.is_some());
        if app.doc.cons.distances.iter().any(|c| c.expr == "platte_b") && app.distance_edit.is_none() {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (events, check)
}

/// A vector with a slightly leaning first segment: H, a click on that segment: its second node moves
/// until the segment lies level (the first node stays).
fn align_line(app: &mut App) -> (Vec<Event>, Check) {
    app.dim_mode = None;
    app.tool = DrawTool::Select;
    app.edit.selection.clear();
    let id = app.add_shape(shape_edit::Path::new(vec![[100.0, 160.0], [160.0, 168.0], [160.0, 176.0]], false));
    app.selftest_rect = Some(id);
    let on_segment = app.to_screen([115.0, 162.0]);
    let check: Check = Box::new(move |app| {
        let nodes = app.doc.shapes.iter().find(|s| s.id == id).and_then(|s| s.nodes()).unwrap_or_default();
        let msg = format!("{} Waagrecht/Senkrecht, Knoten {nodes:?}, Modus: {:?}, pick {:?}", app.doc.cons.aligns.len(), app.align_mode.is_some(), { let mut items = app.doc.shapes.clone(); items.push(shape_edit::constraints::plate_item(app.doc.job.width, app.doc.job.height)); shape_edit::constraints::pick(&items, [45.0, 162.0], 4.0) });
        if app.doc.cons.aligns.len() == 1 && nodes.len() == 3 && near(nodes[1][1], nodes[0][1], 1e-6) && near(nodes[0][1], 160.0, 1e-6) && near(nodes[1][0], 160.0, 1e-6) {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    let events = vec![
        key(egui::Key::H),
        Event::PointerMoved(on_segment),
        Event::PointerMoved(on_segment),
        Event::PointerButton { pos: on_segment, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::default() },
        Event::PointerButton { pos: on_segment, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::default() },
    ];
    (events, check)
}

/// Click the symbol (it is chosen) and press Delete: the constraint goes, the segment stays level.
/// A polyline whose first segment is held horizontal (as H makes it), chosen (so its mark shows).
fn aligned_line(app: &mut App) {
    use shape_edit::constraints::{Align, Anchor, Orient};
    app.tool = DrawTool::Select;
    let id = app.add_shape(shape_edit::Path::new(vec![[100.0, 160.0], [160.0, 160.0], [160.0, 176.0]], false));
    app.edit.selection = vec![id];
    app.selftest_rect = Some(id);
    app.doc.cons.aligns.push(Align { a: Anchor::Point(id, 0), b: Anchor::Point(id, 1), orient: Orient::Horizontal });
    app.apply_constraints();
    app.recompute_all();
}

fn align_delete(app: &mut App) -> (Vec<Event>, Check) {
    let id = app.selftest_rect.expect("made by aligned_line");
    let Some((_, r)) = app.align_labels.first().cloned() else { return (vec![], Box::new(|_| Err("kein Symbol gezeichnet".into()))) };
    let at = r.center();
    let check: Check = Box::new(move |app| {
        let nodes = app.doc.shapes.iter().find(|s| s.id == id).and_then(|s| s.nodes()).unwrap_or_default();
        let msg = format!("{} Waagrecht/Senkrecht, Knoten {nodes:?}", app.doc.cons.aligns.len());
        if app.doc.cons.aligns.is_empty() && nodes.len() == 3 && near(nodes[1][1], nodes[0][1], 1e-6) {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    let events = vec![
        Event::PointerMoved(at),
        Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::default() },
        Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::default() },
        Event::PointerMoved(Pos2::new(5.0, 5.0)),
        key(egui::Key::Delete),
    ];
    (events, check)
}

/// Two points of two shapes (the corners of two new rectangles): level, the second shape moves up
/// or down, not sideways.
fn align_two_points(app: &mut App) -> (Vec<Event>, Check) {
    let a = app.add_shape(shape_edit::Rect::new([40.0, 130.0], 20.0, 20.0));
    let b = app.add_shape(shape_edit::Rect::new([90.0, 140.0], 20.0, 20.0));
    // A's lower-left corner (30/120) and B's lower-left corner (80/130)
    let click = |p: Pos2| {
        [Event::PointerMoved(p), Event::PointerMoved(p), Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::default() }, Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::default() }]
    };
    app.recompute_all();
    let mut events = vec![key(egui::Key::H)];
    events.extend(click(app.to_screen([30.0, 120.0])));
    events.extend(click(app.to_screen([80.0, 130.0])));
    let check: Check = Box::new(move |app| {
        let ll = |id: Guid| app.doc.shapes.iter().find(|s| s.id == id).and_then(|s| s.bounds()).map(|(lo, _)| lo);
        let (Some(la), Some(lb)) = (ll(a), ll(b)) else { return Err("Rechtecke fehlen".into()) };
        let msg = format!("{} Waagrecht/Senkrecht, A unten links {:.1}/{:.1}, B {:.1}/{:.1}", app.doc.cons.aligns.len(), la[0], la[1], lb[0], lb[1]);
        if app.doc.cons.aligns.len() == 1 && near(la[1], lb[1], 1e-6) && near(lb[0], 80.0, 1e-6) && near(la[1], 120.0, 1e-6) {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (events, check)
}

/// Drag the first toolpath's grip below the last row: it becomes the last one, the others move up.
/// The person's document (picture-215/217): a text poured into a closed outline, an offset ghost 5 mm
/// around the outline, a V-carve on the text and a cut-out on the ghost. Both toolpaths must be
/// worked out — the cut-out hangs on a shape that is rebuilt every frame, not stored.
/// A text poured into an outline, the outline's offset ghost cut out and the text V-carved:
/// what the poured-text stages start from. Returns the outline and its ghost.
fn poured_text_setup(app: &mut App) -> (Guid, Guid) {
    let text = app.add_shape(shape_edit::Text::new([150.0, 110.0], "CncCraft", 30.0));
    let outline = app.add_shape(shape_edit::Path::new(vec![[20.0, 95.0], [150.0, 85.0], [280.0, 95.0], [280.0, 125.0], [150.0, 135.0], [20.0, 125.0]], true));
    app.doc.cons.text_fits.push(shape_edit::vector::envelope::TextFit { text, outline });
    let ghost = app.new_id();
    app.doc.cons.offsets.push(shape_edit::Offset { source: outline, ghost, dist: 5.0, expr: "5".into() });
    let mut v = crate::toolpath::default_toolpath("vcarve", &app.lib, &app.doc.job, vec![text]);
    v.name = "Selbsttest-V-Carving".into();
    let mut c = crate::toolpath::default_toolpath("cutout", &app.lib, &app.doc.job, vec![ghost]);
    c.name = "Selbsttest-Cutout".into();
    app.doc.toolpaths.push(v);
    app.doc.toolpaths.push(c);
    app.selftest_pair = Some((outline, ghost));
    // the way a project is opened: the toolpaths are asked for before the ghost exists
    app.recompute_all();
    (outline, ghost)
}

fn poured_text_prep(app: &mut App) {
    poured_text_setup(app);
}

fn poured_text_with_offset_cutout(app: &mut App) -> (Vec<Event>, Check) {
    let (_, ghost) = poured_text_setup(app);
    let check: Check = Box::new(move |app| {
        let moves = |name: &str| app.doc.toolpaths.iter().find(|t| t.name == name).map(|t| t.moves.len());
        let (v, c) = (moves("Selbsttest-V-Carving"), moves("Selbsttest-Cutout"));
        let msg = format!("V-Carving {v:?} Bahnen, Cutout {c:?} Bahnen, Geist da: {}", app.doc.shapes.iter().any(|s| s.id == ghost));
        if v.is_some_and(|n| n > 0) && c.is_some_and(|n| n > 0) {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (let_frames_pass(app, 60), check)
}

/// The outline is made 20 % wider (as a finished resize gesture leaves it): the poured text and the
/// ghost follow, and within a second both toolpaths carry the new geometry.
fn poured_text_outline_resized(app: &mut App) -> (Vec<Event>, Check) {
    let (outline, _ghost) = app.selftest_pair.expect("made by poured_text_prep");
    let x_extent = |app: &App, name: &str| -> Option<f64> {
        let tp = app.doc.toolpaths.iter().find(|t| t.name == name)?;
        let (lo, hi) = tp.moves.iter().filter(|m| !m.rapid).map(|m| m.to[0]).fold((f64::MAX, f64::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)));
        (hi > lo).then_some(hi - lo)
    };
    let before_cut = x_extent(app, "Selbsttest-Cutout");
    let before_v = x_extent(app, "Selbsttest-V-Carving");
    // scale the outline as a finished resize gesture would — recorded as a command, so the history
    // revision moves and the recalculation service recomputes both toolpaths
    let snap = app.snapshot();
    if let Some(it) = app.doc.shapes.iter_mut().find(|s| s.id == outline) {
        *it = it.scaled([150.0, 110.0], 1.2, 1.0);
    }
    app.push_undo_from(snap);
    let check: Check = Box::new(move |app| {
        let (cut, v) = (x_extent(app, "Selbsttest-Cutout"), x_extent(app, "Selbsttest-V-Carving"));
        let msg = format!("Cutout-Breite {before_cut:?} → {cut:?}, V-Carving-Breite {before_v:?} → {v:?}");
        let grew = |b: Option<f64>, a: Option<f64>| matches!((b, a), (Some(b), Some(a)) if a > b * 1.1);
        if grew(before_cut, cut) && grew(before_v, v) {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (let_frames_pass(app, 60), check)
}

/// A cut-out is added through the editor's path, and right after it something asks for the
/// toolpaths again (a shape moved, a constraint settled). The old queue cancelled the new toolpath's
/// own computation and dropped it until everything went quiet (picture-217: ~30 s). Now it is in the
/// list at once and gets its moves within a few frames.
fn cutout_added_during_recompute(app: &mut App) -> (Vec<Event>, Check) {
    let frame = app.doc.shapes.iter().find(|s| matches!(&s.shape, Shape::Rect(r) if r.corner_radius > 0.0)).map(|s| s.id).expect("example has the cut-out frame");
    let before = app.doc.toolpaths.len();
    let mut tp = crate::toolpath::default_toolpath("cutout", &app.lib, &app.doc.job, vec![frame]);
    tp.name = "Selbsttest-Cutout".into();
    let ctx = app.egui_ctx.clone().expect("the window has drawn a frame");
    app.compute_in_background(tp, None, &ctx);
    // and straight away another reason to recompute everything, several times
    for _ in 0..5 {
        app.recompute_all();
    }
    let in_list_at_once = app.doc.toolpaths.len() == before + 1;
    let check: Check = Box::new(move |app| {
        let cut = app.doc.toolpaths.iter().find(|t| t.name == "Selbsttest-Cutout");
        let moves = cut.map_or(0, |t| t.moves.len());
        let msg = format!("sofort in der Liste: {in_list_at_once}, Werkzeugwege {} (vorher {before}), Bahnen des Cutouts: {moves}", app.doc.toolpaths.len());
        if in_list_at_once && app.doc.toolpaths.len() == before + 1 && moves > 0 {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (let_frames_pass(app, 30), check)
}

fn toolpath_list_drag(app: &mut App) -> (Vec<Event>, Check) {
    app.vars_open = false;
    let before: Vec<String> = app.doc.toolpaths.iter().map(|t| t.name.clone()).collect();
    let Some(first) = app.tp_grips.first().cloned() else { return (vec![], Box::new(|_| Err("keine Liste gezeichnet".into()))) };
    let last = app.tp_grips.last().cloned().unwrap_or(first);
    let check: Check = Box::new(move |app| {
        let now: Vec<String> = app.doc.toolpaths.iter().map(|t| t.name.clone()).collect();
        let mut want = before.clone();
        let moved = want.remove(0);
        want.push(moved);
        let msg = format!("Reihenfolge {now:?}");
        if now == want {
            Ok(msg)
        } else {
            Err(format!("{msg}, erwartet {want:?}"))
        }
    });
    let by = Vec2::new(0.0, last.center().y - first.center().y + 30.0);
    (drag(first.center(), by), check)
}

/// H again: the mode is over.
fn align_mode_stays(_app: &mut App) -> (Vec<Event>, Check) {
    let check: Check = Box::new(|app| {
        let msg = format!("Modus an: {}", app.align_mode.is_some());
        if app.align_mode.is_some() { Ok(msg) } else { Err(msg) }
    });
    (vec![key(egui::Key::H), key(egui::Key::H)], check)
}

fn align_mode_off(_app: &mut App) -> (Vec<Event>, Check) {
    let check: Check = Box::new(|app| {
        let msg = format!("Modus an: {}", app.align_mode.is_some());
        if app.align_mode.is_none() { Ok(msg) } else { Err(msg) }
    });
    (vec![key(egui::Key::H), key(egui::Key::Escape)], check)
}

/// K (Punkt auf Linie / Coincident): click a corner of one shape, then a side of another; the
/// point's shape rucks onto the line, keeping its along-line place, and one constraint is stored.
fn on_line_two_shapes(app: &mut App) -> (Vec<Event>, Check) {
    app.tool = DrawTool::Select;
    // A stays put; B's lower-left corner must land on A's right side (x = 70)
    let a = app.add_shape(shape_edit::Rect::new([60.0, 40.0], 20.0, 20.0));
    let b = app.add_shape(shape_edit::Rect::new([100.0, 50.0], 16.0, 16.0));
    let click = |p: Pos2| {
        [Event::PointerMoved(p), Event::PointerMoved(p), Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::default() }, Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::default() }]
    };
    let mut events = vec![key(egui::Key::K)];
    // B's lower-left corner is at (92, 42); A's right side is the segment x = 70 from y 30..50
    events.extend(click(app.to_screen([92.0, 42.0])));
    events.extend(click(app.to_screen([70.0, 40.0])));
    let check: Check = Box::new(move |app| {
        let ll = |id: Guid| app.doc.shapes.iter().find(|s| s.id == id).and_then(|s| s.bounds()).map(|(lo, _)| lo);
        let (Some(la), Some(lb)) = (ll(a), ll(b)) else { return Err("Rechtecke fehlen".into()) };
        let msg = format!("{} Punkt-auf-Linie, A unten links {:.1}/{:.1}, B {:.1}/{:.1}", app.doc.cons.on_lines.len(), la[0], la[1], lb[0], lb[1]);
        // B's corner now on x = 70 (A's right side), its y (42) kept; A did not move
        if app.doc.cons.on_lines.len() == 1 && near(lb[0], 70.0, 1e-6) && near(lb[1], 42.0, 1e-6) && near(la[0], 50.0, 1e-6) {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (events, check)
}

/// A line tangent to a circle, then the tangent segment is deleted: the circle must stay where it
/// is (not snap to another segment), the tangent is dropped, and an undo brings both back.
fn tangent_segment_delete_and_undo(app: &mut App) -> (Vec<Event>, Check) {
    app.tool = DrawTool::Select;
    app.doc.cons.tangents.clear();
    // an L-shaped polyline (two segments) and a circle sitting on the first (bottom) segment
    let line = app.add_shape(shape_edit::Path::new(vec![[20.0, 40.0], [120.0, 40.0], [120.0, 110.0]], false));
    let circle = app.add_shape(shape_edit::Circle::new([70.0, 60.0], 20.0));
    // tangent of the bottom segment (edge index 4) to the circle; solve so it sits on it
    app.doc.cons.tangents.push(shape_edit::Tangent { line: shape_edit::Anchor::Edge(line, 4), round: circle, moves_line: false });
    app.apply_constraints();
    let centre = |app: &App, id: Guid| app.doc.shapes.iter().find(|s| s.id == id).and_then(|s| if let shape_edit::Shape::Circle(c) = &s.shape { Some(c.center) } else { None });
    let on_bottom = centre(app, circle);
    let check: Check = Box::new(move |app| {
        let now = centre(app, circle);
        let msg = format!("{} Tangente(n), Kreis bei {now:?} (war auf dem unteren Segment {on_bottom:?})", app.doc.cons.tangents.len());
        // after deleting the bottom segment: no tangent left, and the circle did not move
        if app.doc.cons.tangents.is_empty() && now == on_bottom {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    // delete the bottom segment (click it with the erase tool, away from the circle), dropping the tangent
    app.tool = DrawTool::Erase;
    let at = app.to_screen([30.0, 40.0]);
    let events = vec![
        Event::PointerMoved(at),
        Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::default() },
        Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::default() },
    ];
    (events, check)
}

/// After the delete above: an undo brings the tangent and the full polyline back.
fn tangent_delete_undo_restores(app: &mut App) -> (Vec<Event>, Check) {
    // the segment with the tangent erased (as in `tangent_segment_delete_and_undo`), then ⌘Z
    let (mut events, _) = tangent_segment_delete_and_undo(app);
    events.push(Event::Key { key: egui::Key::Z, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::COMMAND });
    let check: Check = Box::new(move |app| {
        let msg = format!("Tangenten nach Löschen und Undo: {}", app.doc.cons.tangents.len());
        if app.doc.cons.tangents.len() == 1 {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (events, check)
}

/// D again: the mode is over and clicks select once more.
fn distance_mode_stays(_app: &mut App) -> (Vec<Event>, Check) {
    let check: Check = Box::new(|app| {
        let msg = format!("Modus an: {}", app.dim_mode.is_some());
        if app.dim_mode.is_some() { Ok(msg) } else { Err(msg) }
    });
    (vec![key(egui::Key::D), key(egui::Key::D)], check)
}

fn distance_mode_off(_app: &mut App) -> (Vec<Event>, Check) {
    let check: Check = Box::new(|app| {
        let msg = format!("Modus an: {}", app.dim_mode.is_some());
        if app.dim_mode.is_none() { Ok(msg) } else { Err(msg) }
    });
    (vec![key(egui::Key::D), key(egui::Key::Escape)], check)
}

fn vars_escape(app: &mut App) -> (Vec<Event>, Check) {
    // the size fields open with a word typed that is no variable, then Esc
    let id = rect_sized_by_vars(app, &[("hoehe", "50"), ("breite", "hoehe*2")], "breite", "hoehe");
    app.edit.selection = vec![id];
    app.open_dims(id);
    let idle = app.to_screen([app.doc.job.width / 2.0, -20.0]);
    let check: Check = Box::new(move |app| {
        let Some(it) = app.doc.shapes.iter().find(|s| s.id == id) else { return Err("Rechteck fehlt".into()) };
        let (lo, hi) = it.bounds().unwrap_or_default();
        let msg = format!("Felder offen: {}, Breite {:.1}", app.dims.is_some(), hi[0] - lo[0]);
        if app.dims.is_none() && near(hi[0] - lo[0], 100.0, 1e-6) {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![Event::PointerMoved(idle), Event::PointerMoved(idle), Event::Text("nope".into()), key(egui::Key::Enter), key(egui::Key::Escape)], check)
}

/// Drag the rectangle's corner-radius grip (its "selected decoration") towards its middle.
fn corner_radius_grip(app: &mut App) -> (Vec<Event>, Check) {
    let (id, r) = fresh_rect(app);
    app.tool = DrawTool::Select;
    app.edit.selection = vec![id];
    app.edit.rotate_mode = false;
    let Some(g) = app.edit.grips(&app.doc.shapes).first().copied() else { return (vec![], Box::new(|_| Err("kein Griff".into()))) };
    let from = app.to_screen(g.at);
    let by = (app.to_screen(r.center) - from).normalized() * 20.0;
    let want = match Shape::Rect(r.clone()).with_grip(g.kind, app.to_mm(from + by)) {
        Shape::Rect(w) => w.corner_radius,
        _ => 0.0,
    };
    let check: Check = Box::new(move |app| {
        let Some(Shape::Rect(r2)) = app.doc.shapes.iter().find(|s| s.id == id).map(|s| &s.shape) else { return Err("Rechteck fehlt".into()) };
        let msg = format!("Eckenradius {:.2} mm (erwartet {:.2}), Größe {:.1}×{:.1}", r2.corner_radius, want, r2.width, r2.height);
        if want > 1.0 && near(r2.corner_radius, want, 0.6) && r2.width == r.width && r2.height == r.height {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (drag(from, by), check)
}

/// With the rectangle selected, press N: node editing, and the rectangle becomes a plain vector.
fn node_key(app: &mut App) -> (Vec<Event>, Check) {
    let Some(id) = app.doc.shapes.iter().rev().find(|s| matches!(s.shape, Shape::Rect(_))).map(|s| s.id) else {
        return (vec![], Box::new(|_| Err("kein Rechteck".into())));
    };
    app.tool = DrawTool::Select;
    app.edit.selection = vec![id];
    let check: Check = Box::new(move |app| {
        let nodes = app.doc.shapes.iter().find(|s| s.id == id).and_then(|s| s.nodes()).map_or(0, |n| n.len());
        let msg = format!("Werkzeug {:?}, {} Knoten", app.tool, nodes);
        if app.tool == DrawTool::NodeEdit && nodes >= 4 {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![key(egui::Key::N)], check)
}

/// Drag the ellipse with ⌃ held: the original stays, a moved copy is made and selected.
fn ctrl_copy(app: &mut App) -> (Vec<Event>, Check) {
    let ell = find(app, |s| matches!(s, Shape::Ellipse(_))).expect("example has an ellipse");
    app.tool = DrawTool::Select;
    app.edit.selection.clear();
    // this stage checks copy + move only. In the busy example scene the snap policies (especially
    // equal-gap) would nudge the free-dragged copy, so switch them off for a clean move. They are
    // the last snapping-dependent stage, so leaving them off for the rest is fine.
    app.snap_to_geometry = false;
    app.snap_to_center = false;
    app.snap_to_gap = false;
    let c = ell.shape.center();
    let px = 50.0;
    let mm = px as f64 / app.zoom as f64;
    let before = app.doc.shapes.iter().filter(|s| matches!(s.shape, Shape::Ellipse(_))).count();
    let check: Check = Box::new(move |app| {
        let centres: Vec<Pt> = app.doc.shapes.iter().filter(|s| matches!(s.shape, Shape::Ellipse(_))).map(|s| s.shape.center()).collect();
        let kept = centres.iter().any(|p| near(p[0], c[0], 1e-6) && near(p[1], c[1], 1e-6));
        let copied = centres.iter().any(|p| near(p[0], c[0] + mm, 0.6) && near(p[1], c[1], 0.01));
        let sel_new = app.edit.selection.len() == 1 && app.edit.selection[0] != ell.id;
        let msg = format!("{} → {} Ellipsen, Original geblieben: {kept}, Kopie verschoben: {copied}, Kopie ausgewählt: {sel_new}", before, centres.len());
        if centres.len() == before + 1 && kept && copied && sel_new {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    let grab = app.to_screen([c[0] - 55.0, c[1]]);
    (drag(grab, Vec2::new(px, 0.0)), check)
}

/// The distances that sit on one shape (its own sizes), for the tests.
fn own_distances(app: &App, id: Guid) -> Vec<&shape_edit::Distance> {
    app.doc.cons.distances.iter().filter(|c| c.from.shape() == id && c.to.shape() == id).collect()
}


fn key(k: egui::Key) -> Event {
    Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::default() }
}

/// A fresh rectangle (40 × 20 mm round 120/100) on the empty sheet of an isolated stage, nothing
/// selected: what a stage about one rectangle starts from.
fn fresh_rect(app: &mut App) -> (Guid, shape_edit::Rect) {
    let r = shape_edit::Rect::new([120.0, 100.0], 40.0, 20.0);
    let id = app.add_shape(r.clone());
    app.edit.selection.clear();
    app.recompute_all();
    (id, r)
}

/// The variables `vars` (name, formula) and a rectangle with its lower-left corner at 90/95 whose
/// width is typed as `w` and height as `h` (both formulas): what the variable stages start from.
fn rect_sized_by_vars(app: &mut App, vars: &[(&str, &str)], w: &str, h: &str) -> Guid {
    app.tool = DrawTool::Select;
    app.mode = super::ViewMode::TwoD;
    for (name, expr) in vars {
        app.doc.vars.set(name, expr);
    }
    app.vars_dirty = true;
    app.refresh_vars();
    app.vars_committed = app.doc.vars.list.iter().map(|v| v.name.clone()).collect();
    let id = app.add_shape(shape_edit::Rect::new([100.0, 100.0], 20.0, 10.0));
    let idx = app.doc.shapes.len() - 1;
    let value = |app: &App, e: &str| shape_edit::calc::eval(e, &app.doc.derived.vars_resolved).unwrap_or(1.0);
    let (wv, hv) = (value(app, w), value(app, h));
    app.set_dimension(idx, Dim::Width, wv, Some(w.into()));
    app.set_dimension(idx, Dim::Height, hv, Some(h.into()));
    app.recompute_all();
    app.edit.selection.clear();
    app.selftest_rect = Some(id);
    id
}

fn new_rect(app: &App) -> Option<(Guid, shape_edit::Rect)> {
    app.doc.shapes.iter().rev().find_map(|s| match &s.shape {
        Shape::Rect(r) if r.corner_radius == 0.0 => Some((s.id, r.clone())),
        _ => None,
    })
}

/// A rectangle drawn: its width field has the cursor, a formula is typed and Enter pressed.
fn type_width(app: &mut App) -> (Vec<Event>, Check) {
    // a rectangle drawn: its width field has the cursor when the drag ends
    app.tool = DrawTool::Rect;
    app.edit.selection.clear();
    let (from, to) = (app.to_screen([50.0, 50.0]), app.to_screen([90.0, 80.0]));
    let mut events = drag(from, to - from);
    let check: Check = Box::new(|app| {
        let Some((_, r)) = new_rect(app) else { return Err("kein Rechteck".into()) };
        let msg = format!("Breite {:.2} mm, Höhe {:.2} mm", r.width, r.height);
        if (r.width - 75.0).abs() < 1e-9 {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    events.extend([Event::Text("150/2".into()), key(egui::Key::Enter)]);
    (events, check)
}

/// Open the rectangle's size fields again: typing replaces the selected width, Tab goes to the
/// height with its value selected, and a click beside the shape takes both, like Enter, without
/// changing the selection.
fn tab_then_click(app: &mut App) -> (Vec<Event>, Check) {
    let (id, _) = fresh_rect(app);
    app.tool = DrawTool::Select;
    app.edit.selection = vec![id];
    app.open_dims(id);
    // empty canvas below the material
    let click = app.to_screen([app.doc.job.width / 2.0, -20.0]);
    let check: Check = Box::new(move |app| {
        let Some(Shape::Rect(r)) = app.doc.shapes.iter().find(|s| s.id == id).map(|s| &s.shape) else { return Err("Rechteck fehlt".into()) };
        let msg = format!("Breite {:.2}, Höhe {:.2}, Felder offen: {}, ausgewählt: {}", r.width, r.height, app.dims.is_some(), app.edit.selection == vec![id]);
        if r.width == 50.0 && r.height == 20.0 && app.dims.is_none() && app.edit.selection == vec![id] {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    let events = vec![
        Event::Text("50".into()),
        key(egui::Key::Tab),
        Event::Text("20".into()),
        Event::PointerMoved(click),
        Event::PointerButton { pos: click, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::default() },
        Event::PointerButton { pos: click, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::default() },
    ];
    (events, check)
}

/// Clicking the selected rectangle once more used to start the rotate mode; rotating shapes is not
/// possible for now (it comes back later as an angle constraint), so nothing turns.
fn reclick_rotates(app: &mut App) -> (Vec<Event>, Check) {
    let (id, _) = fresh_rect(app);
    app.tool = DrawTool::Select;
    app.edit.selection = vec![id];
    app.edit.rotate_mode = false;
    let (lo, hi) = bounds_of(app, id);
    // the rectangle is selected already: one more click on its bottom edge, away from its handle
    let on_edge = app.to_screen([lo[0] + (hi[0] - lo[0]) * 0.3, lo[1]]);
    let events = vec![
        Event::PointerMoved(on_edge),
        Event::PointerButton { pos: on_edge, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::default() },
        Event::PointerButton { pos: on_edge, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::default() },
    ];
    let check: Check = Box::new(move |app| {
        let Some(Shape::Rect(r)) = app.doc.shapes.iter().find(|s| s.id == id).map(|s| &s.shape) else { return Err("Rechteck fehlt".into()) };
        let msg = format!("Drehmodus: {}, Drehung {:.1}°", app.edit.rotate_mode, r.rotation);
        // the second click switches to rotating; nothing is turned yet
        if app.edit.rotate_mode && r.rotation == 0.0 {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (events, check)
}

/// Its bottom edge kept level (a horizontal line constraint): that holds the angle.
fn rotate_held_by_constraint(app: &mut App) -> (Vec<Event>, Check) {
    let (id, _) = fresh_rect(app);
    app.tool = DrawTool::Select;
    app.edit.selection = vec![id];
    app.edit.rotate_mode = true;
    use shape_edit::constraints::{Align, Anchor, Orient};
    app.doc.cons.aligns.push(Align { a: Anchor::Point(id, 0), b: Anchor::Point(id, 1), orient: Orient::Horizontal });
    let held = app.doc.cons.pins_angle(&app.doc.shapes, &[id]);
    // and the press itself must say so: the frame's lock comes after the setup
    app.edit.rotate_locked = held;
    let (events, _) = handle_quarter_turn(app, id);
    let check: Check = Box::new(move |app| {
        let Some(Shape::Rect(r)) = app.doc.shapes.iter().find(|s| s.id == id).map(|s| &s.shape) else { return Err("Rechteck fehlt".into()) };
        let msg = format!("Winkel festgehalten: {held}, gesperrt: {}, Drehung {:.1}°", app.edit.rotate_locked, r.rotation);
        if held && app.edit.rotate_locked && r.rotation == 0.0 {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (events, check)
}

/// How many level-line constraints sit on the newest rectangle.
fn aligns_on(app: &App, id: Guid) -> usize {
    app.doc.cons.aligns.iter().filter(|c| c.a.shape() == id).count()
}

/// A level-line constraint on a fresh rectangle, picked and deleted with Entf.
fn constraint_delete(app: &mut App) -> (Vec<Event>, Check) {
    let (id, _) = fresh_rect(app);
    use shape_edit::constraints::{Align, Anchor, Orient};
    app.doc.cons.aligns.push(Align { a: Anchor::Point(id, 0), b: Anchor::Point(id, 1), orient: Orient::Horizontal });
    let i = app.doc.cons.aligns.len() - 1;
    app.tool = DrawTool::Select;
    app.selected_constraint = Some(super::distance::LabelTarget::Align(i));
    let check: Check = Box::new(move |app| {
        let msg = format!("Waagrecht-Constraints danach {}", aligns_on(app, id));
        if aligns_on(app, id) == 0 { Ok(msg) } else { Err(msg) }
    });
    (vec![key(egui::Key::Delete)], check)
}

/// After the delete above: an undo brings the constraint back, and redo can delete it again.
fn constraint_delete_undoes(app: &mut App) -> (Vec<Event>, Check) {
    let (id, _) = fresh_rect(app);
    use shape_edit::constraints::{Align, Anchor, Orient};
    app.doc.cons.aligns.push(Align { a: Anchor::Point(id, 0), b: Anchor::Point(id, 1), orient: Orient::Horizontal });
    app.selected_constraint = Some(super::distance::LabelTarget::Align(app.doc.cons.aligns.len() - 1));
    app.delete_selected_constraint();
    app.do_undo();
    let check: Check = Box::new(move |app| {
        let msg = format!("Waagrecht-Constraints {}, Wiederholen möglich: {}", aligns_on(app, id), app.history.can_redo());
        if aligns_on(app, id) == 1 && app.history.can_redo() { Ok(msg) } else { Err(msg) }
    });
    (vec![], check)
}

/// Two rectangles lined up left, then top, with the tool column's buttons: one undo step each.
fn align_two_shapes(app: &mut App) -> (Vec<Event>, Check) {
    let (a, b) = (app.new_id(), app.new_id());
    app.doc.shapes.push(shape_edit::Item::new(a, shape_edit::Rect::new([20.0, 20.0], 30.0, 10.0)));
    app.doc.shapes.push(shape_edit::Item::new(b, shape_edit::Rect::new([45.0, 60.0], 10.0, 25.0)));
    app.edit.selection = vec![a, b];
    app.column_click(super::icons::Icon::AlignLeft);
    app.column_click(super::icons::Icon::AlignTop);
    let check: Check = Box::new(move |app| {
        let (la, ha) = bounds_of(app, a);
        let (lb, hb) = bounds_of(app, b);
        let msg = format!("links {:.1}/{:.1}, oben {:.1}/{:.1}", la[0], lb[0], ha[1], hb[1]);
        // the leftmost left edge (5) and the topmost top edge (72.5) are where both go
        if (la[0] - 5.0).abs() < 1e-9 && (lb[0] - 5.0).abs() < 1e-9 && (ha[1] - 72.5).abs() < 1e-9 && (hb[1] - 72.5).abs() < 1e-9 { Ok(msg) } else { Err(msg) }
    });
    (vec![], check)
}

/// A click on a fresh rectangle's lower left corner in the fix mode pins it.
fn fix_by_click(app: &mut App) -> (Vec<Event>, Check) {
    let id = app.new_id();
    app.doc.shapes.push(shape_edit::Item::new(id, shape_edit::Rect::new([150.0, 100.0], 40.0, 20.0)));
    app.edit.selection.clear();
    app.toggle_fix_mode();
    let at = app.to_screen([130.0, 90.0]);
    let check: Check = Box::new(move |app| {
        let fix = app.doc.cons.fixes.iter().find(|f| f.point.shape() == id);
        let msg = format!("Fixierungen {}, an {:?}", app.doc.cons.fixes.len(), fix.map(|f| f.at));
        if fix.is_some_and(|f| f.at == [130.0, 90.0]) { Ok(msg) } else { Err(msg) }
    });
    let events = vec![Event::PointerMoved(at), Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::default() }, Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::default() }];
    (events, check)
}

/// The circular pattern tool: a click on a fresh rectangle, then on a free point 50 mm left of
/// its middle, opens the dialog with that centre.
fn circle_pattern_picks_centre(app: &mut App) -> (Vec<Event>, Check) {
    let id = app.new_id();
    app.doc.shapes.push(shape_edit::Item::new(id, shape_edit::Rect::new([250.0, 60.0], 20.0, 10.0)));
    app.edit.selection.clear();
    app.fix_mode = None;
    app.pattern_form = None;
    app.tool = DrawTool::ArrayCircle;
    let click = |at: egui::Pos2| vec![Event::PointerMoved(at), Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::default() }, Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::default() }];
    let mut events = click(app.to_screen([260.0, 60.0]));
    events.extend(click(app.to_screen([200.0, 60.0])));
    let check: Check = Box::new(move |app| {
        let c = app.pattern_form.as_ref().and_then(|d| d.circular.as_ref().map(|c| (d.source, c.center)));
        let msg = format!("Muster für {:?}", c);
        if c.is_some_and(|(s, at)| s == id && (at[0] - 200.0).abs() < 0.6 && (at[1] - 60.0).abs() < 0.6) { Ok(msg) } else { Err(msg) }
    });
    (events, check)
}

/// A 20×10 rectangle at 250/60 turned 4 times round a free centre at 200/60 (as the circular
/// pattern tool makes it); returns the rectangle.
fn make_circle_pattern(app: &mut App) -> Guid {
    app.tool = DrawTool::Select;
    app.edit.selection.clear();
    let source = app.add_shape(shape_edit::Rect::new([250.0, 60.0], 20.0, 10.0));
    let circular = cnc_core::pattern::Circular { count: "4".into(), angle: "360".into(), center: [200.0, 60.0], around: None };
    app.apply_pattern_form(&super::PatternForm { source, group: None, cols: "1".into(), rows: "1".into(), dist_x: "0".into(), dist_y: "0".into(), circular: Some(circular), error: None });
    app.pattern_form = None;
    app.recompute_all();
    source
}

/// The circular pattern of [`make_circle_pattern`], nothing chosen.
fn circle_pattern_of_four(app: &mut App) {
    make_circle_pattern(app);
    app.selected_constraint = None;
}

/// The circular pattern of [`make_circle_pattern`], the pattern itself chosen (its centre clicked).
fn circle_pattern_chosen_prep(app: &mut App) {
    make_circle_pattern(app);
    app.selected_constraint = app.doc.patterns.iter().find(|p| p.circular.is_some()).map(|p| super::distance::LabelTarget::Pattern(p.group));
}

/// The pattern made with 4 pieces: three copies, turned a quarter each round the centre.
fn circle_pattern_made(app: &mut App) -> (Vec<Event>, Check) {
    let source = make_circle_pattern(app);
    let check: Check = Box::new(move |app| {
        let Some(p) = app.doc.patterns.iter().find(|p| p.source == source) else { return Err("kein Muster".into()) };
        let mut mids: Vec<[i64; 2]> = app.doc.shapes.iter().filter(|s| s.id != source && s.groups.contains(&p.group)).filter_map(|s| s.bounds()).map(|(lo, hi)| [((lo[0] + hi[0]) / 2.0).round() as i64, ((lo[1] + hi[1]) / 2.0).round() as i64]).collect();
        mids.sort();
        let msg = format!("Kopien bei {mids:?}");
        if mids == vec![[150, 60], [200, 10], [200, 110]] { Ok(msg) } else { Err(msg) }
    });
    (vec![], check)
}

/// A click on the centre marker of the circular pattern (at 200/60) chooses the pattern, as a
/// constraint's symbol.
fn circle_pattern_chosen(app: &mut App) -> (Vec<Event>, Check) {
    let Some(group) = app.doc.patterns.iter().find(|p| p.circular.is_some()).map(|p| p.group) else { return (vec![], Box::new(|_| Err("kein Kreismuster".into()))) };
    let at = app.to_screen([200.0, 60.0]);
    let events = vec![Event::PointerMoved(at), Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::default() }, Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::default() }];
    let check: Check = Box::new(move |app| {
        let msg = format!("gewählt: {}", app.selected_constraint.is_some());
        if matches!(app.selected_constraint, Some(super::distance::LabelTarget::Pattern(g)) if g == group) { Ok(msg) } else { Err(msg) }
    });
    (events, check)
}

/// Entf with the pattern chosen: the pattern and its copies go, the source stays, out of the group.
fn circle_pattern_deleted(app: &mut App) -> (Vec<Event>, Check) {
    let Some((group, source)) = app.doc.patterns.iter().find(|p| p.circular.is_some()).map(|p| (p.group, p.source)) else { return (vec![], Box::new(|_| Err("kein Kreismuster".into()))) };
    let check: Check = Box::new(move |app| {
        let left = app.doc.shapes.iter().filter(|s| s.groups.contains(&group)).count();
        let src = app.doc.shapes.iter().any(|s| s.id == source);
        let msg = format!("Muster noch da: {}, Formen in der Gruppe: {left}, Form da: {src}", app.doc.patterns.iter().any(|p| p.group == group));
        if !app.doc.patterns.iter().any(|p| p.group == group) && left == 0 && src { Ok(msg) } else { Err(msg) }
    });
    (vec![key(egui::Key::Delete)], check)
}

/// A circular pattern round a free centre at 260/40 whose height is already held by a distance from
/// the plate's bottom: in the dimension mode a click on the centre and one on the plate's left
/// edge give the second distance, its value field open.
/// As in the field: the source chosen, six pieces, a y distance from the plate's top edge whose
/// dimension line runs right beside the centre (its extension line starts on it). D, the centre,
/// the left plate edge, 60: the centre goes to x 60 and stays at y 100.
fn circle_centre_x_beside_its_y_line(app: &mut App) -> (Vec<Event>, Check) {
    let id = app.add_shape(shape_edit::Rect::new([90.0, 110.0], 20.0, 20.0));
    let circular = cnc_core::pattern::Circular { count: "6".into(), angle: "360".into(), center: [150.0, 100.0], around: None };
    app.apply_pattern_form(&super::PatternForm { source: id, group: None, cols: "1".into(), rows: "1".into(), dist_x: "0".into(), dist_y: "0".into(), circular: Some(circular), error: None });
    app.tool_form = None;
    app.selected_constraint = None;
    let Some(group) = app.doc.patterns.iter().find(|p| p.source == id).map(|p| p.group) else { return (vec![], Box::new(|_| Err("kein Muster".into()))) };
    app.doc.cons.distances.push(shape_edit::Distance { from: shape_edit::Anchor::Edge(shape_edit::constraints::PLATE, 2), to: shape_edit::Anchor::Point(group, 0), axis: shape_edit::Axis::Aligned, expr: "100".into(), place: [167.0, 150.0], offset: None });
    app.apply_constraints();
    app.recompute_all();
    app.edit.selection = vec![id];
    let click = |at: egui::Pos2| vec![Event::PointerMoved(at), Event::PointerMoved(at), Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::default() }, Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::default() }];
    let mut events = vec![key(egui::Key::D)];
    events.extend(click(app.to_screen([150.0, 100.0])));
    events.extend(click(app.to_screen([0.0, 60.0])));
    events.push(Event::PointerMoved(app.to_screen([75.0, 60.0])));
    events.extend(click(app.to_screen([75.0, 60.0])));
    events.push(Event::Text("60".into()));
    events.push(key(egui::Key::Enter));
    let check: Check = Box::new(move |app| {
        let centre = app.doc.patterns.iter().find(|p| p.group == group).and_then(|p| p.circular.as_ref()).map(|c| c.center);
        let ds: Vec<_> = app.doc.cons.distances.iter().map(|c| (c.from, c.to, c.expr.clone())).collect();
        let msg = format!("Mittelpunkt {centre:?}, Maße {ds:?}, Wahl {:?}, gewähltes Constraint {:?}, Feld offen {}", app.dim_mode.as_ref().map(|m| (m.first, m.second)), app.selected_constraint.is_some(), app.distance_edit.is_some());
        if centre.is_some_and(|c| near(c[0], 60.0, 1e-6) && near(c[1], 100.0, 1e-6)) && ds.len() == 2 { Ok(msg) } else { Err(msg) }
    });
    (events, check)
}

fn circle_centre_second_dimension(app: &mut App) -> (Vec<Event>, Check) {
    let id = app.add_shape(shape_edit::Rect::new([300.0, 40.0], 20.0, 10.0));
    let circular = cnc_core::pattern::Circular { count: "4".into(), angle: "360".into(), center: [260.0, 40.0], around: None };
    app.apply_pattern_form(&super::PatternForm { source: id, group: None, cols: "1".into(), rows: "1".into(), dist_x: "0".into(), dist_y: "0".into(), circular: Some(circular), error: None });
    app.tool_form = None;
    app.selected_constraint = None;
    let Some(group) = app.doc.patterns.iter().find(|p| p.source == id).map(|p| p.group) else { return (vec![], Box::new(|_| Err("kein Muster".into()))) };
    app.doc.cons.distances.push(shape_edit::Distance { from: shape_edit::Anchor::Edge(shape_edit::constraints::PLATE, 0), to: shape_edit::Anchor::Point(group, 0), axis: shape_edit::Axis::Aligned, expr: "40".into(), place: [240.0, 20.0], offset: None });
    app.recompute_all();
    app.edit.selection.clear();
    app.dim_mode = None;
    app.toggle_dim_mode();
    let click = |at: egui::Pos2| vec![Event::PointerMoved(at), Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::default() }, Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::default() }];
    let mut events = click(app.to_screen([260.0, 40.0]));
    events.extend(click(app.to_screen([0.0, 120.0])));
    // placed between the two (a horizontal distance), then 50 typed
    events.push(Event::PointerMoved(app.to_screen([130.0, 70.0])));
    events.extend(click(app.to_screen([130.0, 70.0])));
    events.push(Event::Text("50".into()));
    events.push(key(egui::Key::Enter));
    let check: Check = Box::new(move |app| {
        let picks = app.dim_mode.as_ref().map(|m| (m.first, m.second));
        let centre = app.doc.patterns.iter().find(|p| p.group == group).and_then(|p| p.circular.as_ref()).map(|c| c.center);
        let source = app.doc.shapes.iter().find(|s| s.id == id).and_then(|s| s.bounds()).map(|(lo, hi)| [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0]);
        let to_centre = app.doc.cons.distances.iter().filter(|c| c.to.shape() == group || c.from.shape() == group).count();
        let items = app.with_plate();
        let at = shape_edit::constraints::pick(&items, [260.0, 40.0], 1.0);
        let centre_item = items.iter().find(|i| i.id == group).map(|i| (i.bounds(), i.hidden, i.frozen));
        let c = app.to_screen([260.0, 40.0]);
        let labels: Vec<bool> = app.distance_labels.iter().map(|(_, r)| r.contains(c)).collect();
        let lines: Vec<f32> = app.distance_lines.iter().map(|(_, [a, b])| (*a - c).length().min((*b - c).length())).collect();
        let msg = format!("Mittelpunkt {centre:?}, Urform-Mitte {source:?}, {to_centre} Maße am Mittelpunkt, Label am Zentrum {labels:?}, Linienenden {lines:?}, pick am Zentrum {at:?}, Zentrum-Element {centre_item:?}, Wahl {picks:?}, Feld offen: {}", app.distance_edit.is_some());
        // x now 50 (the new distance), y still 40 (the first), the source went along at its radius
        let held = centre.is_some_and(|c| near(c[0], 50.0, 1e-6) && near(c[1], 40.0, 1e-6)) && source.is_some_and(|s| near(s[0], 90.0, 1e-6) && near(s[1], 40.0, 1e-6));
        if to_centre == 2 && held && app.distance_edit.is_none() && picks.is_none_or(|(f, _)| f.is_none()) { Ok(msg) } else { Err(msg) }
    });
    (events, check)
}

/// The pinned rectangle dragged 30 mm to the right with the select tool: it does not move.
/// A 40×20 rectangle at 150/100 with its lower-left corner (130/90) pinned, as F makes it.
fn fixed_rect(app: &mut App) {
    app.tool = DrawTool::Select;
    app.edit.selection.clear();
    app.add_shape(shape_edit::Rect::new([150.0, 100.0], 40.0, 20.0));
    let mut items = app.doc.shapes.clone();
    items.push(shape_edit::constraints::plate_item(app.doc.job.width, app.doc.job.height));
    let corner = shape_edit::constraints::pick(&items, [130.0, 90.0], 0.5).expect("the lower-left corner");
    app.doc.cons.fixes.push(shape_edit::constraints::Fix::here(&items, corner).expect("a corner is a point"));
    app.apply_constraints();
    app.recompute_all();
}

fn fixed_shape_stays(app: &mut App) -> (Vec<Event>, Check) {
    let Some(id) = app.doc.cons.fixes.last().map(|f| f.point.shape()) else { return (vec![], Box::new(|_| Err("keine Fixierung".into()))) };
    let from = app.to_screen([150.0, 100.0]);
    let by = app.to_screen([180.0, 100.0]) - from;
    let check: Check = Box::new(move |app| {
        let (lo, _) = bounds_of(app, id);
        let msg = format!("Ecke unten links {:.1}/{:.1}", lo[0], lo[1]);
        if (lo[0] - 130.0).abs() < 1e-6 && (lo[1] - 90.0).abs() < 1e-6 { Ok(msg) } else { Err(msg) }
    });
    (drag(from, by), check)
}

/// A drag of the rotate handle a quarter turn to the left, and the shape's corner handles shown.
fn handle_quarter_turn(app: &App, id: Guid) -> (Vec<Event>, usize) {
    let (lo, hi) = bounds_of(app, id);
    let handles = app.edit.visible_handles(&app.doc.shapes).len();
    let Some(h) = app.edit.rotate_handle(&app.doc.shapes, app.view()) else { return (vec![], handles) };
    // from straight above the middle to as far left of it
    let c = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
    let to = [c[0] - (h[1] - c[1]), c[1]];
    let from = app.to_screen(h);
    (drag(from, app.to_screen(to) - from), handles)
}

fn rotate_by_handle(app: &mut App) -> (Vec<Event>, Check) {
    let (id, _) = fresh_rect(app);
    // its width typed in (as in the size field): that is no reason not to turn
    if let Some(idx) = app.doc.shapes.iter().position(|s| s.id == id) {
        app.set_dimension(idx, Dim::Width, 75.0, Some("150/2".into()));
        app.recompute_all();
    }
    app.tool = DrawTool::Select;
    app.edit.selection = vec![id];
    app.edit.rotate_mode = true;
    let typed = app.doc.cons.distances.iter().any(|c| c.from.shape() == id && c.to.shape() == id);
    let width = match app.doc.shapes.iter().find(|s| s.id == id).map(|s| &s.shape) { Some(Shape::Rect(r)) => r.width, _ => 0.0 };
    let (events, handles) = handle_quarter_turn(app, id);
    let check: Check = Box::new(move |app| {
        let Some(Shape::Rect(r)) = app.doc.shapes.iter().find(|s| s.id == id).map(|s| &s.shape) else { return Err("Rechteck fehlt".into()) };
        let shown = app.edit.shown_angle(&app.doc.shapes);
        let bound = app.doc.shapes.iter().find(|s| s.id == id).is_some_and(|s| s.bound.iter().any(|(d, _)| *d == Dim::Width));
        let msg = format!("Eck-Anfasser: {handles}, Drehung {:.1}°, Feld zeigt {:.1}°, Breite getippt: {typed}, {width:.2} → {:.2} mm, als Bindung: {bound}", r.rotation, shown, r.width);
        if handles == 0 && near(r.rotation, 90.0, 0.5) && near(shown, 90.0, 0.5) && typed && bound && near(r.width, width, 1e-6) {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (events, check)
}

fn draw_snapped_rect(app: &mut App) -> (Vec<Event>, Check) {
    app.tool = DrawTool::Rect;
    app.edit.selection.clear();
    // snapping is a setting of the app, not of the drawing: this stage needs it on
    app.snap_to_geometry = true;
    app.snap_to_center = true;
    app.snap_to_gap = true;
    // a shape to snap onto: its lower-left corner sits at (50, 50)
    let anchor = app.add_shape(shape_edit::Rect::new([60.0, 60.0], 20.0, 20.0));
    let before: Vec<Guid> = app.doc.shapes.iter().map(|s| s.id).collect();
    // start a new rectangle 4 px off that shape's lower-left corner (50, 50): inside the snap radius.
    // The workpiece corner is no longer a snap anchor — only elements and groups are.
    let from = app.to_screen([50.0, 50.0]) + Vec2::new(4.0, -3.0);
    let to = app.to_screen([90.0, 80.0]);
    let check: Check = Box::new(move |app| {
        let new: Vec<&Item> = app.doc.shapes.iter().filter(|s| !before.contains(&s.id) && s.id != anchor).collect();
        let Some(Shape::Rect(r)) = new.first().map(|s| &s.shape) else {
            return Err(format!("{} neue Formen, kein Rechteck", new.len()));
        };
        let lo = [r.center[0] - r.width / 2.0, r.center[1] - r.height / 2.0];
        let msg = format!("Ecke {:.2}/{:.2} mm (Ziel 50/50)", lo[0], lo[1]);
        if (lo[0] - 50.0).abs() < 1e-9 && (lo[1] - 50.0).abs() < 1e-9 {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (drag(from, to - from), check)
}

impl SelfTest {
    pub(super) fn new() -> Self {
        SelfTest { frame: 0, stable: 0, last_view: None, stage: 0, queue: VecDeque::new(), check: None, settle: 0, failures: 0, resetting: false, busy_since: None }
    }
}

/// A press-drag-release gesture from `from` by `by` screen points, in small steps.
fn drag(from: Pos2, by: Vec2) -> Vec<Event> {
    let mut ev = vec![Event::PointerMoved(from), Event::PointerButton { pos: from, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::default() }];
    for i in 1..=8 {
        ev.push(Event::PointerMoved(from + by * (i as f32 / 8.0)));
    }
    ev.push(Event::PointerButton { pos: from + by, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::default() });
    ev
}

fn find(app: &App, f: impl Fn(&Shape) -> bool) -> Option<Item> {
    app.doc.shapes.iter().find(|s| f(&s.shape)).cloned()
}

fn bounds_of(app: &App, id: Guid) -> (Pt, Pt) {
    app.doc.shapes.iter().find(|s| s.id == id).and_then(Editable::bounds).unwrap_or_default()
}

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

fn handle_screen(app: &App, id: Guid, h: Handle) -> Pos2 {
    let (lo, hi) = selection_bounds(&app.doc.shapes, &[id]).unwrap_or_default();
    app.to_screen(handle_point(lo, hi, app.view().handle_pad, h))
}

fn resize_left(app: &mut App) -> (Vec<Event>, Check) {
    let star = find(app, |s| matches!(s, Shape::Rect(_))).expect("example has the cut-out frame");
    app.tool = DrawTool::Select;
    app.edit.selection = vec![star.id];
    let (lo, hi) = bounds_of(app, star.id);
    let px = 40.0;
    let mm = px as f64 / app.zoom as f64;
    let check: Check = Box::new(move |app| {
        let (l2, h2) = bounds_of(app, star.id);
        let msg = format!("links {:.1}→{:.1} mm, rechts {:.1}→{:.1} mm", lo[0], l2[0], hi[0], h2[0]);
        if near(l2[0], lo[0] - mm, 0.6) && near(h2[0], hi[0], 0.01) && near(l2[1], lo[1], 0.01) {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (drag(handle_screen(app, star.id, Handle::Left), Vec2::new(-px, 0.0)), check)
}

fn resize_corner(app: &mut App) -> (Vec<Event>, Check) {
    // a circle shows a ring with four side handles (no corners): its right handle makes it larger,
    // the left side stays
    let circle = find(app, |s| matches!(s, Shape::Circle(_))).expect("example has holes");
    app.edit.selection = vec![circle.id];
    let (lo, hi) = bounds_of(app, circle.id);
    let px = 30.0;
    let dx = px as f64 / app.zoom as f64;
    let corner = handle_screen(app, circle.id, Handle::BottomRight);
    let check: Check = Box::new(move |app| {
        let (l2, h2) = bounds_of(app, circle.id);
        let msg = format!("Breite {:.1}→{:.1} mm, links {:.1}→{:.1} mm", hi[0] - lo[0], h2[0] - l2[0], lo[0], l2[0]);
        if near(l2[0], lo[0], 0.01) && near(h2[0], hi[0] + dx, 0.6) {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    // (the corner of a circle's box does nothing, see the library test; the side handle works)
    let _ = corner;
    (drag(handle_screen(app, circle.id, Handle::Right), Vec2::new(px, 0.0)), check)
}

fn move_shape(app: &mut App) -> (Vec<Event>, Check) {
    let ell = find(app, |s| matches!(s, Shape::Ellipse(_))).expect("example has an ellipse");
    app.edit.selection.clear();
    // this stage checks a plain move; the busy example scene would otherwise snap the shape, so
    // switch the snap policies off (the snap stage re-enables them before it runs)
    app.snap_to_geometry = false;
    app.snap_to_center = false;
    app.snap_to_gap = false;
    let c = ell.shape.center();
    let px = 60.0;
    let mm = px as f64 / app.zoom as f64;
    let check: Check = Box::new(move |app| {
        let c2 = app.doc.shapes.iter().find(|s| s.id == ell.id).map(|s| s.shape.center()).unwrap_or_default();
        let msg = format!("Mitte {:.1}/{:.1} → {:.1}/{:.1} mm, ausgewählt: {}", c[0], c[1], c2[0], c2[1], app.edit.selection == vec![ell.id]);
        if near(c2[0], c[0] + mm, 0.6) && near(c2[1], c[1], 0.01) && app.edit.selection == vec![ell.id] {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    // grab it on its line, at the left end (vectors are picked on their line)
    let grab = app.to_screen([c[0] - 55.0, c[1]]);
    (drag(grab, Vec2::new(px, 0.0)), check)
}

fn band_select(app: &mut App) -> (Vec<Event>, Check) {
    app.edit.selection.clear();
    let mut holes: Vec<Guid> = app.doc.shapes.iter().filter(|s| matches!(s.shape, Shape::Circle(_))).map(|s| s.id).collect();
    holes.sort();
    // a box around the three drill holes on the right, starting on empty material
    let from = app.to_screen([235.0, 175.0]);
    // far enough right for the right-hand holes of the example (by pixels, so it depends on zoom)
    let to = app.to_screen([285.0, 25.0]);
    let check: Check = Box::new(move |app| {
        let mut sel = app.edit.selection.clone();
        sel.sort();
        let msg = format!("{} von {} Bohrungen ausgewählt", sel.iter().filter(|id| holes.contains(id)).count(), holes.len());
        if holes.len() == 3 && sel == holes {
            Ok(msg)
        } else {
            Err(format!("{msg}, Auswahl {sel:?}"))
        }
    });
    (drag(from, to - from), check)
}

fn drag_node(app: &mut App) -> (Vec<Event>, Check) {
    // the hexagon of the example
    let star = find(app, |s| matches!(s, Shape::Polygon(_) | Shape::Path(_))).expect("example has a hexagon");
    app.edit.selection = vec![star.id];
    app.to_curves();
    app.tool = DrawTool::NodeEdit;
    let item = app.doc.shapes.iter().find(|s| s.id == star.id).cloned().expect("star is still there");
    let n0 = item.nodes().expect("curves have nodes")[0];
    let (px, py) = (25.0, -15.0);
    let (dx, dy) = (px as f64 / app.zoom as f64, -py as f64 / app.zoom as f64);
    let check: Check = Box::new(move |app| {
        let n = app.doc.shapes.iter().find(|s| s.id == star.id).and_then(|s| s.nodes()).map(|n| n[0]).unwrap_or_default();
        let msg = format!("Knoten {:.1}/{:.1} → {:.1}/{:.1} mm", n0[0], n0[1], n[0], n[1]);
        if near(n[0], n0[0] + dx, 0.6) && near(n[1], n0[1] + dy, 0.6) {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (drag(app.to_screen(n0), Vec2::new(px, py)), check)
}

impl App {
    /// Feed the next synthetic event, run checks, finish when every stage has run.
    pub(super) fn selftest_input(&mut self, raw: &mut egui::RawInput) {
        let Some(mut t) = self.selftest.take() else { return };
        t.frame += 1;
        // a steady clock (60 frames a second), so a slow frame rate when the window isn't in
        // front can't stretch a click past egui's click time
        raw.time = Some(t.frame as f64 / 60.0);
        // wait until the window has its final size and the view has stopped changing: gestures
        // are computed from the view, and macOS may resize a new window a few frames late
        let view = (self.zoom.to_bits(), self.origin.x.to_bits(), self.origin.y.to_bits(), raw.screen_rect.map(|r| (r.width().to_bits(), r.height().to_bits())));
        if (t.stage == 0 || t.resetting) && t.queue.is_empty() && t.last_view != Some(view) {
            t.last_view = Some(view);
            t.stable = 0;
        } else {
            t.stable += 1;
        }
        if t.frame > 15 && t.stable >= 20 {
            // the keys a stage holds stay down until its gesture is through
            if t.stage > 0 && !t.queue.is_empty() {
                raw.modifiers = STAGES[t.stage - 1].held;
            }
            if let Some(e) = t.queue.pop_front() {
                // WHY: a key with modifiers (⌘Z) is only seen as such when they are held this frame
                if let Event::Key { modifiers, .. } = &e {
                    if !modifiers.is_none() {
                        raw.modifiers = *modifiers;
                    }
                }
                raw.events.push(e);
            } else if let Some(check) = t.check.take() {
                // the background work this stage set off must have landed first (at most 15 s)
                // busy = work is on its way through the recalc service, OR a change is noted but
                // not yet published this frame (the stage's setup just marked the document changed)
                let busy = self.recalc.busy() || self.recalc.unpublished();
                let waited_out = t.busy_since.get_or_insert_with(std::time::Instant::now).elapsed().as_secs_f64() > 15.0;
                if t.settle < 3 || (busy && !waited_out) {
                    t.settle += 1;
                    t.check = Some(check);
                } else {
                    t.busy_since = None;
                    t.settle = 0;
                    let name = STAGES[t.stage - 1].name;
                    match check(self) {
                        Ok(msg) => println!("OK      {name}: {msg}"),
                        Err(msg) => {
                            t.failures += 1;
                            println!("FEHLER  {name}: {msg}");
                        }
                    }
                }
            } else if t.stage < STAGES.len() {
                // a stage that opens a new feature first resets the workspace to its baseline, then
                // waits for the view to re-fit and the side panels to settle before its setup turns
                // world points into screen clicks (a layout shift between setup and click moved a
                // "D" click 125 px off its corner).
                let reset = STAGES[t.stage].reset;
                if reset != Reset::Keep && !t.resetting {
                    match reset {
                        Reset::Empty => self.new_job(self.doc.job.clone()),
                        Reset::Example => self.load_example(),
                        Reset::Keep => {}
                    }
                    // WHY: a script the stage before left playing (or holding at a teleprompt)
                    // would act on this stage; it ends with the reset, as when its window closes
                    self.script_drop();
                    self.script_open = false;
                    // an identical, stable layout: no transient tool-form panel, selecting tool
                    self.tool_form = None;
                    self.tool = DrawTool::Select;
                    if let Some(prep) = STAGES[t.stage].prep {
                        prep(self);
                    }
                    t.resetting = true;
                    t.stable = 0;
                    t.last_view = None;
                } else if (self.recalc.busy() || self.recalc.unpublished() || (self.script_playing() && self.presenter.waiting.is_none())) && t.busy_since.get_or_insert_with(std::time::Instant::now).elapsed().as_secs_f64() <= 15.0 {
                    // WHY: the reset (and `prep`) set off toolpath work, or a script `prep` played
                    // is still working through its lines; the setup must see them done (or the
                    // script waiting for the presenter), as a person would before acting
                } else {
                    t.busy_since = None;
                    t.resetting = false;
                    // a stage that panics in its setup fails alone; the run goes on with the next
                    let run = STAGES[t.stage].run;
                    let set_up = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(self)));
                    let (events, check): (Vec<Event>, Check) = match set_up {
                        Ok(stage) => stage,
                        Err(why) => {
                            let why = why.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| why.downcast_ref::<String>().cloned()).unwrap_or_default();
                            (vec![], Box::new(move |_| Err(format!("Aufbau abgestürzt: {why}"))))
                        }
                    };
                    t.queue.extend(events);
                    t.check = Some(check);
                    t.stage += 1;
                }
            } else {
                println!("{} von {} Prüfungen bestanden", STAGES.len() - t.failures, STAGES.len());
                std::process::exit(if t.failures == 0 { 0 } else { 1 });
            }
        }
        self.selftest = Some(t);
    }
}

/// The script window is open with a teleprompter text showing and the virtual cursor busy; closing
/// the window must take the prompt, the avatar and the virtual mouse away from the main window.
fn closing_script_window_clears_overlays(app: &mut App) -> (Vec<Event>, Check) {
    use super::demo::Step;
    app.script_open = true;
    app.script_was_open = true;
    // a text to speak showing, and the virtual cursor working (busy): both belong to the script
    app.presenter.prompt = Some("Hallo".into());
    app.demo.push([Step::Wait(600)]);
    let had_prompt = app.presenter.prompt.is_some();
    let had_cursor = app.demo.busy();
    // close the window (as its ✕ would); the teardown runs next frame in script_ui
    app.script_open = false;
    let check: Check = Box::new(move |app| {
        let msg = format!(
            "vorher Text {had_prompt} / Maus {had_cursor}; nachher Text {:?}, Maus {} (sichtbar {}), Avatar {}, Titel {}, Untertext {}",
            app.presenter.prompt,
            app.demo.busy(),
            app.demo.on,
            app.presenter.avatar.is_some(),
            app.title_overlay.is_some(),
            app.text_overlay.is_some(),
        );
        if had_prompt && had_cursor && app.presenter.prompt.is_none() && !app.demo.busy() && !app.demo.on && app.presenter.avatar.is_none() && app.title_overlay.is_none() && app.text_overlay.is_none() {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (let_frames_pass(app, 5), check)
}

/// The text goes to a second layer that is switched off: it is not picked by a click, and the
/// toolpath that cuts it has nothing left to cut (so the export carries nothing of it either).
fn layer_hidden(app: &mut App) -> (Vec<Event>, Check) {
    // the variables window of the stages before is closed: it would sit over the middle of the sheet
    app.vars_open = false;
    app.new_var = None;
    let text = find(app, |s| matches!(s, Shape::Text(_))).expect("example has the text");
    let layer = app.doc.layers.add("Beschriftung");
    app.doc.layers.activate(1);
    for it in app.doc.shapes.iter_mut().filter(|s| s.id == text.id) {
        it.layer = layer;
    }
    app.doc.layers.set_visible(layer, false);
    app.tool = DrawTool::Select;
    app.edit.selection.clear();
    let (lo, hi) = bounds_of(app, text.id);
    let centre = app.to_screen([(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0]);
    let click = vec![
        Event::PointerMoved(centre),
        Event::PointerButton { pos: centre, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::default() },
        Event::PointerButton { pos: centre, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::default() },
    ];
    let check: Check = Box::new(move |app| {
        let hidden = app.doc.shapes.iter().find(|s| s.id == text.id).is_some_and(|s| s.hidden);
        let picked = app.edit.selection.contains(&text.id);
        let empty = app.doc.toolpaths.iter().filter(|t| t.shape_ids.contains(&text.id) && t.shape_ids.len() == 1).all(|t| !t.problems.is_empty());
        let msg = format!("ausgeblendet: {hidden}, angeklickt gewählt: {picked}, Werkzeugweg leer: {empty}");
        if hidden && !picked && empty {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (click, check)
}

fn layer_shown(app: &mut App) -> (Vec<Event>, Check) {
    let text = find(app, |s| matches!(s, Shape::Text(_))).expect("example has the text");
    let layer = app.doc.shapes.iter().find(|s| s.id == text.id).map_or(1, |s| s.layer);
    app.doc.layers.set_visible(layer, true);
    let (lo, hi) = bounds_of(app, text.id);
    let centre = app.to_screen([(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0]);
    let click = vec![
        Event::PointerMoved(centre),
        Event::PointerButton { pos: centre, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::default() },
        Event::PointerButton { pos: centre, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::default() },
    ];
    let check: Check = Box::new(move |app| {
        let shown = app.doc.shapes.iter().find(|s| s.id == text.id).is_some_and(|s| !s.hidden);
        let picked = app.edit.selection.contains(&text.id);
        let cut = app.doc.toolpaths.iter().filter(|t| t.shape_ids.contains(&text.id)).all(|t| t.moves.len() > 4);
        let msg = format!("sichtbar: {shown}, angeklickt gewählt: {picked}, Werkzeugweg gerechnet: {cut}");
        if shown && picked && cut {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (click, check)
}

/// A circle goes to a locked layer: still drawn and still cut, but a click does not pick it.
fn layer_locked(app: &mut App) -> (Vec<Event>, Check) {
    let circle = find(app, |s| matches!(s, Shape::Circle(_))).expect("example has holes");
    let layer = app.doc.layers.add("Gesperrt");
    app.doc.layers.activate(1);
    for it in app.doc.shapes.iter_mut().filter(|s| s.id == circle.id) {
        it.layer = layer;
    }
    app.doc.layers.set_locked(layer, true);
    app.tool = DrawTool::Select;
    app.edit.selection.clear();
    let (lo, hi) = bounds_of(app, circle.id);
    // on the circle's line (right side), where a click picks it
    let at = app.to_screen([hi[0], (lo[1] + hi[1]) / 2.0]);
    let click = vec![
        Event::PointerMoved(at),
        Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::default() },
        Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::default() },
    ];
    let check: Check = Box::new(move |app| {
        let it = app.doc.shapes.iter().find(|s| s.id == circle.id);
        let (frozen, hidden) = it.map_or((false, true), |s| (s.frozen, s.hidden));
        let picked = app.edit.selection.contains(&circle.id);
        let msg = format!("gesperrt: {frozen}, ausgeblendet: {hidden}, angeklickt gewählt: {picked}");
        if frozen && !hidden && !picked {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (click, check)
}

fn layer_unlocked(app: &mut App) -> (Vec<Event>, Check) {
    let circle = find(app, |s| matches!(s, Shape::Circle(_))).expect("example has holes");
    let layer = app.doc.shapes.iter().find(|s| s.id == circle.id).map_or(1, |s| s.layer);
    app.doc.layers.set_locked(layer, false);
    let (lo, hi) = bounds_of(app, circle.id);
    let at = app.to_screen([hi[0], (lo[1] + hi[1]) / 2.0]);
    let click = vec![
        Event::PointerMoved(at),
        Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::default() },
        Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::default() },
    ];
    let check: Check = Box::new(move |app| {
        let picked = app.edit.selection.contains(&circle.id);
        let msg = format!("angeklickt gewählt: {picked}");
        if picked {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (click, check)
}

/// The centre mark of a selected shape is a handle for moving it, like its outline.
fn move_by_centre(app: &mut App) -> (Vec<Event>, Check) {
    let circle = find(app, |s| matches!(s, Shape::Circle(_))).expect("example has holes");
    app.tool = DrawTool::Select;
    app.edit.selection = vec![circle.id];
    app.edit.rotate_mode = false;
    let (lo, hi) = bounds_of(app, circle.id);
    let centre = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
    let px = 40.0;
    let mm = px as f64 / app.zoom as f64;
    let check: Check = Box::new(move |app| {
        let (l2, h2) = bounds_of(app, circle.id);
        let moved = (l2[0] + h2[0]) / 2.0 - centre[0];
        let msg = format!("Mittelpunkt x {:.1} → {:.1} mm (erwartet etwa +{:.1})", centre[0], (l2[0] + h2[0]) / 2.0, mm);
        if moved > mm * 0.5 && near(h2[0] - l2[0], hi[0] - lo[0], 1e-6) {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (drag(app.to_screen(centre), Vec2::new(px, 0.0)), check)
}

/// The same for a shape that is not selected yet: its centre mark picks it and moves it.
fn move_unselected_by_centre(app: &mut App) -> (Vec<Event>, Check) {
    let rect = find(app, |s| matches!(s, Shape::Ellipse(_))).expect("example has the pocket ellipse");
    app.tool = DrawTool::Select;
    app.edit.selection.clear();
    let (lo, hi) = bounds_of(app, rect.id);
    let centre = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
    let px = 30.0;
    let mm = px as f64 / app.zoom as f64;
    let check: Check = Box::new(move |app| {
        let (l2, h2) = bounds_of(app, rect.id);
        let moved = (l2[0] + h2[0]) / 2.0 - centre[0];
        let picked = app.edit.selection.contains(&rect.id);
        let msg = format!("gewählt: {picked}, verschoben um {moved:.1} mm (erwartet etwa +{mm:.1})");
        if picked && moved > mm * 0.5 {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (drag(app.to_screen(centre), Vec2::new(px, 0.0)), check)
}

/// The preview type and the export choice pick the toolpaths: the visible ones or all of them.
fn scopes(app: &mut App) -> (Vec<Event>, Check) {
    use super::{OutputScope, PreviewScope};
    app.tp_selected = Some(1);
    app.output_scope = OutputScope::All;
    let export_all = app.output_indices();
    // hide the first toolpath: "visible" leaves it out, "all" keeps it
    if let Some(t) = app.doc.toolpaths.first_mut() {
        t.visible = false;
    }
    app.preview_scope = PreviewScope::Visible;
    app.output_scope = OutputScope::Visible;
    let visible = (app.preview_indices(), app.output_indices());
    app.preview_scope = PreviewScope::All;
    let all = app.preview_indices();
    let n = app.doc.toolpaths.len();
    if let Some(t) = app.doc.toolpaths.first_mut() {
        t.visible = true;
    }
    app.preview_scope = PreviewScope::Visible;
    app.output_scope = OutputScope::Visible;
    app.tp_selected = None;
    let check: Check = Box::new(move |_| {
        let msg = format!("export-alle {:?}, sichtbar {:?}/{:?}, alle {:?}", export_all, visible.0, visible.1, all);
        if export_all.len() == n && !visible.0.contains(&0) && !visible.1.contains(&0) && visible.0.len() + 1 == n && all.len() == n {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![], check)
}

/// Copy a shape that has a toolpath, an own size constraint and a distance to the plate: the copy
/// gets its own toolpath and its own size constraint, but not the distance to the plate.
fn copy_paste(app: &mut App) -> (Vec<Event>, Check) {
    use super::shortcuts::Action;
    use shape_edit::{Anchor, Axis, Distance};
    let e = find(app, |s| matches!(s, Shape::Ellipse(_))).expect("example has the pocket ellipse");
    let plate = shape_edit::constraints::PLATE;
    let base = app.doc.cons.distances.len();
    let own = Distance { from: Anchor::Point(e.id, 0), to: Anchor::Point(e.id, 1), axis: Axis::Horizontal, expr: "60".into(), place: [0.0, 0.0], offset: None };
    let to_plate = Distance { from: Anchor::Point(e.id, 4), to: Anchor::Edge(plate, 0), axis: Axis::Horizontal, expr: "100".into(), place: [0.0, 0.0], offset: None };
    app.doc.cons.distances.push(own);
    app.doc.cons.distances.push(to_plate);
    let (shapes, paths) = (app.doc.shapes.len(), app.doc.toolpaths.len());
    app.tool = DrawTool::Select;
    app.edit.selection = vec![e.id];
    app.run(Action::Copy);
    app.run(Action::Paste);
    let pasted = app.edit.selection.clone();
    let check: Check = Box::new(move |app| {
        let new_id = pasted.first().copied().unwrap_or_default();
        let on_copy: Vec<&Distance> = app.doc.cons.distances.iter().filter(|c| c.from.shape() == new_id || c.to.shape() == new_id).collect();
        let own_only = on_copy.len() == 1 && on_copy[0].from.shape() == new_id && on_copy[0].to.shape() == new_id;
        let copy_path = app.doc.toolpaths.iter().filter(|t| t.shape_ids == vec![new_id]).count();
        let msg = format!(
            "Formen {}→{}, Werkzeugwege {}→{} (davon an der Kopie {}), Constraints an der Kopie {} (nur eigene: {}), insgesamt {}→{}",
            shapes, app.doc.shapes.len(), paths, app.doc.toolpaths.len(), copy_path, on_copy.len(), own_only, base, app.doc.cons.distances.len()
        );
        if pasted.len() == 1 && app.doc.shapes.len() == shapes + 1 && app.doc.toolpaths.len() == paths + 1 && copy_path == 1 && own_only {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![], check)
}

/// Paste a copy of a shape twice (each copy brings its toolpath), undo twice, then redo twice: all
/// copies AND all their toolpaths must be back. A redo used to bring shapes back but lose a
/// toolpath, and the paste bookkeeping only reached the newest paste — so the second copy from the
/// bottom lost its path. This drives two cycles to catch exactly that.
fn paste_undo_redo_keeps_toolpath(app: &mut App) -> (Vec<Event>, Check) {
    use super::shortcuts::Action;
    let e = find(app, |s| matches!(s, Shape::Ellipse(_))).expect("example has the pocket ellipse");
    let (shapes, paths) = (app.doc.shapes.len(), app.doc.toolpaths.len());
    app.tool = DrawTool::Select;
    app.edit.selection = vec![e.id];
    app.run(Action::Copy);
    app.run(Action::Paste);
    // paste the same clipboard again: a second, distinct copy with its own paste-log entry
    app.run(Action::Paste);
    let after_paste = (app.doc.shapes.len(), app.doc.toolpaths.len());
    app.run(Action::Undo);
    app.run(Action::Undo);
    let after_undo = (app.doc.shapes.len(), app.doc.toolpaths.len());
    app.run(Action::Redo);
    app.run(Action::Redo);
    let check: Check = Box::new(move |app| {
        let now = (app.doc.shapes.len(), app.doc.toolpaths.len());
        let msg = format!("Start {shapes}/{paths}, nach 2× Einfügen {}/{}, nach 2× Rückgängig {}/{}, nach 2× Wiederholen {}/{}", after_paste.0, after_paste.1, after_undo.0, after_undo.1, now.0, now.1);
        // each paste adds one shape and one toolpath; two undos remove both; two redos bring them all back
        if after_paste == (shapes + 2, paths + 2) && after_undo == (shapes, paths) && now == (shapes + 2, paths + 2) {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (let_frames_pass(app, 20), check)
}

/// On a Mac, ⌘C and ⌘V arrive as copy and paste events, not as keys: they must still work.
fn cmd_c_cmd_v(app: &mut App) -> (Vec<Event>, Check) {
    let circle = find(app, |s| matches!(s, Shape::Circle(_))).expect("example has holes");
    app.tool = DrawTool::Select;
    app.edit.selection = vec![circle.id];
    let before = app.doc.shapes.len();
    let check: Check = Box::new(move |app| {
        let msg = format!("Formen {}→{}", before, app.doc.shapes.len());
        if app.doc.shapes.len() == before + 1 {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![Event::Copy, Event::Paste(String::new())], check)
}

/// The toolpath editor dialog sits at Order::Middle so that its ComboBox popup (Order::Foreground)
/// renders on top.
fn combobox_above_dialog(app: &mut App) -> (Vec<Event>, Check) {
    app.open_editor("profile");
    let check: Check = Box::new(|app| {
        let layer = app.editor_layer;
        let order = layer.map(|l| l.order);
        let is_middle = order == Some(egui::Order::Middle);
        let open = app.editor.is_some();
        let msg = format!("Editor offen: {open}, Dialog-Ebene {:?}, Ordnung {:?} (ComboBox-Popup: Foreground)", layer, order);
        if open && is_middle {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![], check)
}

/// The origin switch hides and shows both the sheet's axis cross and the 3D zero cross.
fn origin_toggle(app: &mut App) -> (Vec<Event>, Check) {
    let switch = |app: &mut App| {
        let sheet = app.sheet.switches().find(|(n, _)| *n == "Koordinatenkreuz").map(|(_, on)| *on);
        let zero = app.view_decos.switches().find(|(n, _)| *n == "Nullpunkt-Achsenkreuz").map(|(_, on)| *on);
        (sheet, zero)
    };
    let start = switch(app);
    app.set_origin_shown(false);
    let off = switch(app);
    app.set_origin_shown(true);
    let on = switch(app);
    let check: Check = Box::new(move |_| {
        let msg = format!("vorher {start:?}, aus {off:?}, an {on:?}");
        if start == (Some(true), Some(true)) && off == (Some(false), Some(false)) && on == (Some(true), Some(true)) {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![], check)
}

/// A tool entry stands above the first toolpath and wherever the tool changes; exporting the
/// visible toolpaths asks about one file or one file for each tool as soon as there is more than
/// one tool, exporting a single toolpath does not.
fn tool_changes(app: &mut App) -> (Vec<Event>, Check) {
    use super::OutputScope;
    app.output_scope = OutputScope::Visible;
    let tools: Vec<&crate::tools::Tool> = app.doc.toolpaths.iter().map(|t| &t.tool).collect();
    let entries = crate::toolgroups::headers(&tools);
    let entry_count = entries.iter().filter(|&&e| e).count();
    let indices = app.output_indices();
    let groups = app.tool_groups(&indices).len();
    // the export window asks for one file or one per tool only with more than one tool
    let asked = app.export_choice(&indices).then(|| indices.clone());
    // one toolpath is one tool: no question
    let asked_for_one = app.export_choice(&indices[..1]);
    let per_tool = {
        let paths: Vec<&crate::toolpath::Toolpath> = indices.iter().map(|&i| &app.doc.toolpaths[i]).collect();
        crate::toolgroups::files(&app.doc.job, &paths, app.pp(), "schild", &crate::transform::to_gcode::ExportMeta::default())
    };
    let check: Check = Box::new(move |_| {
        let names: Vec<&str> = per_tool.iter().map(|f| f.0.as_str()).collect();
        let msg = format!("{entry_count} Werkzeugeinträge in der Liste, {groups} Werkzeuggruppen beim Export, gefragt: {}, bei einem Werkzeugweg gefragt: {asked_for_one}, Dateien {names:?}", asked.is_some());
        let numbered = names.iter().enumerate().all(|(n, f)| f.starts_with(&format!("schild_{:02}_", n + 1)));
        if entries.first() == Some(&true) && entry_count >= groups && groups > 1 && asked == Some(indices.clone()) && !asked_for_one && names.len() == groups && numbered {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![], check)
}

/// Changes since the last save are noticed; replacing the document asks first, and an unchanged
/// document is replaced without a question.
fn unsaved_warning(app: &mut App) -> (Vec<Event>, Check) {
    use super::Pending;
    app.unsaved = None;
    app.mark_clean();
    app.saved_text = app.project_text();
    let clean = !app.is_dirty();
    let before = app.doc.shapes.len();
    let id = app.add_shape(shape_edit::Rect::new([50.0, 50.0], 10.0, 10.0));
    let dirty = app.is_dirty();
    // a value field is open above the drawing: the question must not come up under it, so it is dropped
    app.edit.selection = vec![id];
    app.open_dims(id);
    let field_open = app.dims.is_some();
    app.unsaved = Some(Pending::Close);
    if app.modal_open() {
        app.abort_inputs();
    }
    let field_gone = field_open && app.dims.is_none();
    app.unsaved = None;
    // with changes: the question comes up and nothing is replaced yet
    app.guarded(None, Pending::Example);
    let asked = app.unsaved == Some(Pending::Example) && app.doc.shapes.len() == before + 1;
    app.unsaved = None;
    app.guarded(None, Pending::NewJob);
    let asked_new = app.unsaved == Some(Pending::NewJob) && app.job_dialog.is_none();
    app.unsaved = None;
    // "Nicht speichern" lets closing go on
    app.discard = true;
    let discard_ok = !app.is_dirty();
    app.discard = false;
    // without changes: no question
    app.doc.shapes.retain(|s| s.id != id);
    app.mark_clean();
    app.saved_text = app.project_text();
    app.guarded(None, Pending::NewJob);
    let silent = app.unsaved.is_none() && app.job_dialog.take().is_some();
    let back = app.doc.shapes.len() == before && !app.is_dirty();
    let check: Check = Box::new(move |_| {
        let msg = format!("sauber {clean}, geändert {dirty}, Frage beim Beispiel {asked}, beim neuen Job {asked_new}, „Nicht speichern“ {discard_ok}, ohne Änderung still {silent}, wieder sauber {back}, Eingabefeld vor der Frage weg {field_gone}");
        if clean && dirty && asked && asked_new && discard_ok && silent && back && field_gone {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![], check)
}

/// Unsaved work a program left behind is offered at the start; restored, it belongs to its file
/// again but counts as unsaved, also after the first frames, and the copy it came from goes once
/// this program's own copy of it is written (#94).
fn restore_after_a_crash(app: &mut App) -> (Vec<Event>, Check) {
    use crate::recovery::Store;
    let dir = std::env::temp_dir().join(format!("cnccraft-selftest-recovery-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let store = Store::new(dir.clone());
    let original = dir.join("Kiste.cnccraft");
    // the program that ended without being asked: one rectangle, not saved
    app.add_shape(shape_edit::Rect::new([50.0, 50.0], 10.0, 10.0));
    let text = app.doc.to_file().unwrap_or_default();
    app.new_job(app.doc.job.clone());
    let gone = store.keep();
    if let Ok(gone) = gone {
        gone.write(text, Some(&original));
        gone.end(true);
    }
    // this program starts
    app.recovery = Some(store.clone());
    app.keeper = store.keep().ok();
    app.left_behind = store.left_behind();
    let offered = app.left_behind.len() == 1 && app.left_behind[0].original.as_deref() == Some(original.as_path()) && app.modal_open();
    let old_id = app.left_behind.first().map(|l| l.id.clone()).unwrap_or_default();
    let left = std::mem::take(&mut app.left_behind);
    if let Some(left) = left.into_iter().next() {
        app.guarded(None, super::Pending::Restore(left));
    }
    let restored = app.doc.shapes.len() == 1 && app.path.as_deref() == Some(original.as_path()) && app.is_dirty() && app.unsaved.is_none();
    // the program ends without being asked too: its own copy of the drawing is what is left
    if let Some(keeper) = app.keeper.take() {
        keeper.end(true);
    }
    let now_left = store.left_behind();
    let taken_over = now_left.len() == 1 && now_left[0].id != old_id && now_left[0].original.as_deref() == Some(original.as_path()) && store.text(&now_left[0].id).is_ok_and(|t| cnc_core::document::Document::from_file(&t).is_ok_and(|d| d.shapes.len() == 1));
    app.recovery = None;
    let _ = std::fs::remove_dir_all(&dir);
    let check: Check = Box::new(move |app| {
        let still = app.is_dirty() && app.path.as_ref().is_some_and(|p| p.ends_with("Kiste.cnccraft"));
        let msg = format!("angeboten {offered}, wiederhergestellt und ungespeichert {restored}, nach den ersten Bildern noch ungespeichert {still}, die alte Kopie durch die eigene ersetzt {taken_over}");
        if offered && restored && still && taken_over {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![], check)
}

/// A tile of the recent projects on the start page and the script command `new_job` ask about
/// unsaved changes before they replace the drawing (#11).
fn unsaved_recent_and_script(app: &mut App) -> (Vec<Event>, Check) {
    use super::Pending;
    app.unsaved = None;
    app.mark_clean();
    let id = app.add_shape(shape_edit::Rect::new([50.0, 50.0], 10.0, 10.0));
    let shapes = app.doc.shapes.len();
    let dirty = app.is_dirty();
    let path = std::env::temp_dir().join("cnccraft-selftest-recent.cnccraft");
    app.open_recent(path.clone());
    let asked_recent = app.unsaved == Some(Pending::OpenRecent(path)) && app.doc.shapes.len() == shapes;
    app.unsaved = None;
    let refused = app.agent_new_job(100.0, 80.0, 10.0, shape_edit::units::Unit::Mm, None).is_err();
    let asked_script = matches!(&app.unsaved, Some(Pending::NewJobWith(job)) if job.width == 100.0) && app.doc.shapes.len() == shapes;
    app.unsaved = None;
    // without changes the script command goes ahead at once
    app.doc.shapes.retain(|s| s.id != id);
    app.mark_clean();
    let done = app.agent_new_job(100.0, 80.0, 10.0, shape_edit::units::Unit::Mm, None).is_ok() && app.unsaved.is_none() && app.doc.job.width == 100.0;
    let check: Check = Box::new(move |_| {
        let msg = format!("geändert {dirty}, Frage bei der Kachel {asked_recent}, Skript abgewiesen {refused} und gefragt {asked_script}, ohne Änderung neuer Job {done}");
        if dirty && asked_recent && refused && asked_script && done {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![], check)
}

/// A change is known to the system at once, not half a second later: "Quit" right after it is held
/// back and asks first (#62).
fn quit_right_after_a_change(app: &mut App) -> (Vec<Event>, Check) {
    app.unsaved = None;
    app.mark_clean();
    app.notice_changes(0.0, false);
    app.refresh_dirty(1000.0);
    let clean = !crate::quit::dirty();
    // the change comes within the half second in which the title bar is not looked at again; as
    // every drawing step it is recorded as a step first
    app.push_undo();
    let id = app.add_shape(shape_edit::Rect::new([50.0, 50.0], 10.0, 10.0));
    app.notice_changes(1000.1, false);
    let told = crate::quit::dirty();
    app.doc.shapes.retain(|s| s.id != id);
    app.mark_clean();
    app.refresh_dirty(1001.0);
    let check: Check = Box::new(move |_| {
        let msg = format!("vorher sauber {clean}, gleich nach der Änderung gemeldet {told}");
        if clean && told {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![], check)
}

/// A new job starts without construction lines: two guides are put on the rulers, then a new job
/// is set up; none may be left over from the old job.
fn new_job_clears_guides(app: &mut App) -> (Vec<Event>, Check) {
    use crate::guides::{Guide, GuideAxis};
    app.doc.guides.push(Guide::new(crate::guides::new_guide_id(), GuideAxis::Vertical, 40.0));
    app.doc.guides.push(Guide::new(crate::guides::new_guide_id(), GuideAxis::Horizontal, 25.0));
    let before = app.doc.guides.len();
    app.new_job(app.doc.job.clone());
    let check: Check = Box::new(move |app| {
        let msg = format!("Hilfslinien vorher {before}, nach „Neuer Job“ {}", app.doc.guides.len());
        if before == 2 && app.doc.guides.is_empty() {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (vec![], check)
}

/// With the dimension mode (D) on nothing can be moved: a drag on a rectangle and a drag on a line
/// leave both where they are (moving belongs to the select tool, S). D is switched off again after.
fn dimension_mode_moves_nothing(app: &mut App) -> (Vec<Event>, Check) {
    app.tool = DrawTool::Select;
    app.dim_mode = None;
    let rect = app.add_shape(shape_edit::Rect::new([60.0, 150.0], 30.0, 20.0));
    let line = app.add_shape(shape_edit::Path::new(vec![[120.0, 140.0], [180.0, 140.0], [180.0, 170.0]], false));
    let before: Vec<Option<(Pt, Pt)>> = [rect, line].iter().map(|id| app.doc.shapes.iter().find(|s| s.id == *id).and_then(|s| s.bounds())).collect();
    let mut events = vec![key(egui::Key::D)];
    // the rectangle's left side, and the polyline's level segment, each dragged well away
    events.extend(drag(app.to_screen([45.0, 150.0]), Vec2::new(60.0, -40.0)));
    events.extend(drag(app.to_screen([150.0, 140.0]), Vec2::new(30.0, -50.0)));
    events.push(key(egui::Key::Escape));
    let check: Check = Box::new(move |app| {
        let now: Vec<Option<(Pt, Pt)>> = [rect, line].iter().map(|id| app.doc.shapes.iter().find(|s| s.id == *id).and_then(|s| s.bounds())).collect();
        let msg = format!("vorher {before:?}, nachher {now:?}, D noch an: {}", app.dim_mode.is_some());
        if now == before && app.dim_mode.is_none() {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (events, check)
}

/// The script the teleprompter stages play: a text to speak, a wait for the space bar, a second
/// text, a short pause.
const TELEPROMPTER_SCRIPT: &str = "teleprompt text=\"Hallo, das ist der Teleprompter\"\nwait key=space\nteleprompt text=\"Weiter geht's\"\nwait time=0.5\n";

/// Frames to let pass while the script engine (on its own thread, over the app's channel) works through
/// the lines: one harmless pointer move each, over the status bar.
fn let_frames_pass(app: &App, frames: usize) -> Vec<Event> {
    let at = Pos2::new(app.canvas_rect.center().x, app.canvas_rect.bottom() - 4.0);
    (0..frames).map(|_| Event::PointerMoved(at)).collect()
}

/// Frames that pass with nothing done by the test itself (a focus note, which changes nothing): for
/// a stage whose work is played by the virtual cursor — a pointer event from the test would pull the
/// pointer away from the cursor between its press and release.
fn idle_frames(frames: usize) -> Vec<Event> {
    (0..frames).map(|_| Event::WindowFocused(true)).collect()
}

/// `dimension` as a script line sends it: wrong input is refused at once, with nothing clicked; a
/// right one is played by the virtual mouse — D, a click on the right side of A, one on the left side
/// of B, one to place it, the value typed, D to leave — and B moves so the gap is 30.
/// The O tool, driven with real synthetic input as a person would: a circle is there, O is pressed,
/// the circle is clicked, a value typed and Enter — a ghost offset shape appears, bound to the
/// circle (a relation in `offsets`), driven (not resizable).
fn offset_makes_a_ghost(app: &mut App) -> (Vec<Event>, Check) {
    app.edit.selection.clear();
    app.doc.cons.offsets.clear();
    let c = app.add_shape(shape_edit::Circle::new([120.0, 90.0], 25.0));
    app.selftest_offset_source = Some(c);
    let click = |p: Pos2| {
        [Event::PointerMoved(p), Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::default() }, Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::default() }]
    };
    let mut events = vec![key(egui::Key::O)];
    events.extend(click(app.to_screen([120.0, 90.0])));
    // let the value field take focus before typing (a real person types after it is up); then
    // replace the selected default with 8
    events.push(Event::PointerMoved(app.to_screen([120.0, 90.0])));
    events.push(Event::PointerMoved(app.to_screen([120.0, 90.0])));
    events.push(Event::Text("8".into()));
    events.push(key(egui::Key::Enter));
    let check: Check = Box::new(move |app| {
        let rel = app.doc.cons.offsets.iter().find(|o| o.source == c).cloned();
        let ghost = rel.as_ref().and_then(|o| app.doc.shapes.iter().find(|s| s.id == o.ghost));
        let (gw, resizable) = ghost.and_then(|g| g.bounds().map(|(lo, hi)| (hi[0] - lo[0], g.resizable))).unwrap_or((0.0, true));
        // the ghost is the circle (Ø 50) grown by the stored distance on each side
        let want_w = rel.as_ref().map_or(0.0, |o| 50.0 + 2.0 * o.dist);
        let msg = format!("{} Versätze, Abstand {:?}, Geist-Breite {gw:.1} (soll {want_w:.1}), resizable {resizable}, Feld offen {}", app.doc.cons.offsets.len(), rel.as_ref().map(|o| o.dist), app.offset_edit.is_some());
        let ok = rel.as_ref().is_some_and(|o| o.dist > 0.0) && near(gw, want_w, 2.0) && !resizable && app.offset_edit.is_none();
        if ok {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (events, check)
}

/// The source circle is moved by 20 mm: the ghost follows (sync_offsets rebuilds it around the
/// moved source), keeping its size and its driven (not-resizable) state.
/// A circle Ø 50 at 120/90 with an offset ghost 8 outside it (as O makes it).
fn offset_circle(app: &mut App) {
    app.tool = DrawTool::Select;
    app.edit.selection.clear();
    let c = app.add_shape(shape_edit::Circle::new([120.0, 90.0], 25.0));
    app.selftest_offset_source = Some(c);
    let ghost = app.new_id();
    app.doc.cons.offsets.push(shape_edit::Offset { source: c, ghost, dist: 8.0, expr: "8".into() });
    app.sync_offsets();
    app.recompute_all();
}

fn offset_ghost_follows_and_is_driven(app: &mut App) -> (Vec<Event>, Check) {
    let c = app.selftest_offset_source.expect("made by offset_circle");
    if let Some(it) = app.doc.shapes.iter_mut().find(|s| s.id == c) {
        *it = it.translated(20.0, 0.0);
    }
    app.sync_offsets();
    let gw_before = app.doc.cons.offsets.iter().find(|o| o.source == c).and_then(|o| app.doc.shapes.iter().find(|s| s.id == o.ghost)).and_then(|g| g.bounds()).map(|(lo, hi)| hi[0] - lo[0]).unwrap_or(0.0);
    let check: Check = Box::new(move |app| {
        let Some((lo, hi)) = app.doc.shapes.iter().find(|s| s.id == c).and_then(|s| s.bounds()) else { return Err("Kreis fehlt".into()) };
        let source_cx = (lo[0] + hi[0]) / 2.0;
        let ghost = app.doc.cons.offsets.iter().find(|o| o.source == c).and_then(|o| app.doc.shapes.iter().find(|s| s.id == o.ghost));
        let (gcx, gw, resizable) = ghost.and_then(|g| g.bounds().map(|(lo, hi)| ((lo[0] + hi[0]) / 2.0, hi[0] - lo[0], g.resizable))).unwrap_or((0.0, 0.0, true));
        let msg = format!("Kreis-Mitte x {source_cx:.1}, Geist-Mitte x {gcx:.1}, Geist-Breite {gw:.1} (vorher {gw_before:.1}), resizable {resizable}");
        let ok = near(gcx, source_cx, 1.0) && near(gw, gw_before, 1.0) && !resizable;
        if ok {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (idle_frames(5), check)
}

/// Deleting the offset relation (as the value-label delete does) takes the ghost shape away too —
/// no orphan is left in the drawing.
fn offset_delete_removes_ghost(app: &mut App) -> (Vec<Event>, Check) {
    let c = app.selftest_offset_source.expect("made by offset_circle");
    let ghost = app.doc.cons.offsets.iter().find(|o| o.source == c).map(|o| o.ghost);
    let index = app.doc.cons.offsets.iter().position(|o| o.source == c);
    let had_ghost = ghost.is_some_and(|g| app.doc.shapes.iter().any(|s| s.id == g));
    if let Some(i) = index {
        app.delete_offset(i);
    }
    let check: Check = Box::new(move |app| {
        let relation_gone = !app.doc.cons.offsets.iter().any(|o| o.source == c);
        let ghost_gone = ghost.is_none_or(|g| !app.doc.shapes.iter().any(|s| s.id == g));
        let msg = format!("vorher Geist da {had_ghost}, Beziehung weg {relation_gone}, Geist-Shape weg {ghost_gone}");
        if had_ghost && relation_gone && ghost_gone {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (idle_frames(5), check)
}

/// Two rectangles for the dimension script command: A 20×20 at 60/60, B 20×16 at 110/70.
fn script_pair(app: &mut App) {
    app.tool = DrawTool::Select;
    app.edit.selection.clear();
    let a = app.add_shape(shape_edit::Rect::new([60.0, 60.0], 20.0, 20.0));
    let b = app.add_shape(shape_edit::Rect::new([110.0, 70.0], 20.0, 16.0));
    app.selftest_pair = Some((a, b));
    app.recompute_all();
}

fn dimension_command_edges(app: &mut App) -> (Vec<Event>, Check) {
    let (a, b) = app.selftest_pair.expect("made by script_pair");
    let (sa, sb) = (a.to_string(), b.to_string());
    // refused before anything plays
    let refused = [
        app.agent_dimension(&sa, "middle", &sb, "left", None, None).is_err(),
        app.agent_dimension(&sa, "right", &sb, "left", None, Some("vertical")).is_err(),
        app.agent_dimension(&sa, "right", &sb, "left", Some("0".into()), None).is_err(),
        app.agent_dimension(&sa, "right", &sb, "top", Some("10".into()), None).is_err(),
        app.agent_dimension("99999", "right", &sb, "left", None, None).is_err(),
    ];
    let nothing_queued = !app.script_busy();
    let result = app.agent_dimension(&sa, "right", &sb, "left", Some("30".into()), None);
    let y_before = app.doc.shapes.iter().find(|s| s.id == b).and_then(|s| s.bounds()).map(|(lo, _)| lo[1]);
    let check: Check = Box::new(move |app| {
        let bounds = |id: Guid| app.doc.shapes.iter().find(|s| s.id == id).and_then(|s| s.bounds());
        let (Some((_, ha)), Some((lb, _))) = (bounds(a), bounds(b)) else { return Err("Rechtecke fehlen".into()) };
        use shape_edit::Anchor::Edge;
        let made = app.doc.cons.distances.iter().any(|c| c.from == Edge(a, 1) && c.to == Edge(b, 3) && c.expr == "30");
        let msg = format!(
            "abgelehnt {refused:?}, nichts eingereiht {nothing_queued}, Antwort {result:?}, Constraint {made}, Lücke {:.2}, B unten {:.2} (vorher {y_before:?}), Modus an {}, Feld offen {}, Skript läuft {}",
            lb[0] - ha[0],
            lb[1],
            app.dim_mode.is_some(),
            app.distance_edit.is_some(),
            app.script_busy(),
        );
        let ok = refused.iter().all(|r| *r) && nothing_queued && result.is_ok() && made && near(lb[0] - ha[0], 30.0, 1e-6) && y_before.is_some_and(|y| near(lb[1], y, 1e-9)) && app.dim_mode.is_none() && app.distance_edit.is_none() && !app.script_busy();
        if ok {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (idle_frames(1100), check)
}

/// `dimension` with the plate as the second shape: the ends swap (the plate never moves), and with
/// axis=vertical the lower-left corner of B ends up 20 above the plate's, its x untouched.
fn dimension_command_plate(app: &mut App) -> (Vec<Event>, Check) {
    let (_, b) = app.selftest_pair.expect("made by script_pair");
    let x_before = app.doc.shapes.iter().find(|s| s.id == b).and_then(|s| s.bounds()).map(|(lo, _)| lo[0]);
    // the plate has no corners or middle to measure from, only its four sides
    let refused = [app.agent_dimension(&b.to_string(), "bottom_left", "plate", "bottom_left", Some("20".into()), Some("vertical")).is_err(), app.agent_dimension(&b.to_string(), "center", "plate", "center", None, None).is_err()];
    let result = app.agent_dimension(&b.to_string(), "bottom_left", "plate", "bottom", Some("20".into()), None);
    let check: Check = Box::new(move |app| {
        let Some((lb, _)) = app.doc.shapes.iter().find(|s| s.id == b).and_then(|s| s.bounds()) else { return Err("Rechteck fehlt".into()) };
        use shape_edit::constraints::PLATE;
        use shape_edit::Anchor::{Edge, Point};
        let made = app.doc.cons.distances.iter().any(|c| c.from == Edge(PLATE, 0) && c.to == Point(b, 0) && c.expr == "20");
        let msg = format!("Ecke/Mitte der Platte abgelehnt {refused:?}, Antwort {result:?}, Constraint {made}, B unten links {:.2}/{:.2} (x vorher {x_before:?}), Modus an {}, Skript läuft {}", lb[0], lb[1], app.dim_mode.is_some(), app.script_busy());
        let ok = refused.iter().all(|r| *r) && result.is_ok() && made && near(lb[1], 20.0, 1e-6) && x_before.is_some_and(|x| near(lb[0], x, 1e-6)) && app.dim_mode.is_none() && !app.script_busy();
        if ok {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (idle_frames(1100), check)
}

/// `decoration` and `snap`: the dimensions and the gap snap are switched to the other state and the
/// rulers off, each by the virtual mouse clicking its toolbar button; a switch already as asked is
/// not clicked at all.
fn toolbar_switches_by_script(app: &mut App) -> (Vec<Event>, Check) {
    use super::toolbar_switch::ToolbarSwitch::{Dimensions, Rulers, SnapGap};
    let (dims, gap) = (!app.show_dims, !app.snap_to_gap);
    let rulers_before = app.rulers_shown();
    let changed = |r: Result<String, String>| r.ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()).and_then(|v| v["changed"].as_bool());
    let calls = [changed(app.agent_toolbar_switch(Dimensions, dims)), changed(app.agent_toolbar_switch(SnapGap, gap)), changed(app.agent_toolbar_switch(Rulers, false))];
    // nothing changed yet: the mouse has not arrived
    let waited = app.show_dims != dims && app.snap_to_gap != gap;
    let check: Check = Box::new(move |app| {
        let msg = format!("Antworten {calls:?} (Lineale vorher {rulers_before}), erst nach dem Klick {waited}, Maße {} (soll {dims}), Abstand-Einrasten {} (soll {gap}), Lineale {}, Skript läuft {}", app.show_dims, app.snap_to_gap, app.sheet.is_shown("Lineale"), app.script_busy());
        let ok = calls == [Some(true), Some(true), Some(rulers_before)] && waited && app.show_dims == dims && app.snap_to_gap == gap && !app.sheet.is_shown("Lineale") && !app.script_busy();
        if ok {
            Ok(msg)
        } else {
            Err(msg)
        }
    });
    (idle_frames(500), check)
}

/// A script with `teleprompt` and `wait key=space` is played through the real script engine: the
/// teleprompter shows the text and the script holds, however many frames pass.
/// The teleprompter script played from the script window, as a person does: it is open, and is
/// put beside the main one. The runner waits until it holds at its first text.
fn teleprompter_started(app: &mut App) {
    app.edit.selection.clear();
    app.script_open = true;
    app.script_play(TELEPROMPTER_SCRIPT);
}

/// A rectangle chosen, and a script holding at its second `teleprompt` for "Weiter" (line 3).
fn teleprompter_holding(app: &mut App) {
    let id = app.add_shape(shape_edit::Rect::new([150.0, 100.0], 40.0, 20.0));
    app.edit.selection = vec![id];
    app.script_open = true;
    app.script_play("teleprompt text=\"Hallo, das ist der Teleprompter\"\nwait time=0.1\nteleprompt text=\"Weiter geht's\"\nwait time=0.5\n");
}

fn teleprompter_waits(app: &mut App) -> (Vec<Event>, Check) {
    let events = let_frames_pass(app, 30);
    (
        events,
        Box::new(|app: &App| {
            let errors: Vec<String> = app.script.log.iter().filter(|l| l.error).map(|l| l.text.clone()).collect();
            if !errors.is_empty() {
                return Err(format!("the script failed: {errors:?}"));
            }
            let prompt = app.presenter.prompt.clone();
            let waiting = app.presenter.waiting;
            // side by side: the main window at the left edge, the teleprompter right beside it (or at
            // the screen's right edge, when there is too little room)
            let ctx = app.egui_ctx.as_ref().ok_or("no context")?;
            let main = ctx.input_for(egui::ViewportId::ROOT, |i| i.viewport().outer_rect);
            let prompter = ctx.input_for(egui::ViewportId::from_hash_of("script_window"), |i| i.viewport().outer_rect);
            let monitor = ctx.input_for(egui::ViewportId::ROOT, |i| i.viewport().monitor_size);
            let side_by_side = match (main, prompter, monitor) {
                (Some(m), Some(p), Some(screen)) => m.left().abs() < 2.0 && ((p.left() - m.right()).abs() < 2.0 || (p.right() - screen.x).abs() < 2.0) && p.left() > m.left() && (p.height() - m.height()).abs() < 2.0 && (p.top() - m.top()).abs() < 2.0,
                _ => false,
            };
            // while it waits at the first prompt, the second one is shown faint as what comes next
            let coming = app.teleprompter_coming().to_vec();
            let preview_ok = coming == ["Weiter geht's".to_string()];
            let ok = app.script_playing() && prompt.as_deref() == Some("Hallo, das ist der Teleprompter") && waiting == Some(super::presenter::Continue::Space) && app.teleprompter_shown() && side_by_side && preview_ok;
            let msg = format!("läuft {}, Text {prompt:?}, als Nächstes {coming:?}, wartet auf {:?}, Teleprompter sichtbar {}, nebeneinander {side_by_side} (Hauptfenster {main:?}, Teleprompter {prompter:?}, Bildschirm {monitor:?})", app.script_playing(), waiting.map(|w| w.name()), app.teleprompter_shown());
            if ok { Ok(msg) } else { Err(msg) }
        }),
    )
}

/// The space bar, pressed in the main window, releases the `wait key=space` (and is taken for that
/// only); the script then reaches the SECOND `teleprompt`, which is an implicit wait: the first text
/// stays up and the script holds on "Weiter".
/// While the script waits (for the space bar), the presenter uses the app themselves: their key R
/// reaches it (the rectangle tool), and the virtual cursor follows their mouse and shows the key —
/// so the recording shows what they do. The script still waits.
fn teleprompter_hand_while_waiting(app: &mut App) -> (Vec<Event>, Check) {
    let at = app.canvas_rect.center() + Vec2::new(-40.0, 30.0);
    let r = |pressed| Event::Key { key: egui::Key::R, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE };
    let mut events = vec![Event::PointerMoved(at - Vec2::new(60.0, 0.0)), Event::PointerMoved(at), r(true), Event::Text("r".into()), r(false)];
    events.extend(idle_frames(5));
    (
        events,
        Box::new(move |app: &App| {
            let caps = app.demo.keycaps_shown();
            let msg = format!("Hand führt {}, Werkzeug {:?}, Maus bei {:?} (soll {at:?}), Tasten {caps:?}, wartet auf {:?}", app.presenter.hand, app.tool, app.demo.pos, app.presenter.waiting.map(|w| w.name()));
            let ok = app.presenter.hand && app.tool == DrawTool::Rect && app.demo.pos == at && caps.last().map(String::as_str) == Some("R") && app.presenter.waiting == Some(super::presenter::Continue::Space);
            if ok {
                Ok(msg)
            } else {
                Err(msg)
            }
        }),
    )
}

fn teleprompter_second_holds(app: &mut App) -> (Vec<Event>, Check) {
    let space = |pressed| Event::Key { key: egui::Key::Space, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE };
    // the presenter's hand still: back to selecting (S), then the space bar lets the script go on
    let s_key = |pressed| Event::Key { key: egui::Key::S, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE };
    let mut events = vec![s_key(true), Event::Text("s".into()), s_key(false), space(true), Event::Text(" ".into()), space(false)];
    events.extend(let_frames_pass(app, 150));
    (
        events,
        Box::new(|app: &App| {
            let errors: Vec<String> = app.script.log.iter().filter(|l| l.error).map(|l| l.text.clone()).collect();
            let prompt = app.presenter.prompt.clone();
            let waiting = app.presenter.waiting;
            // the second teleprompt holds on the FIRST text, awaiting the "Weiter" button
            let ok = app.script_playing() && prompt.as_deref() == Some("Hallo, das ist der Teleprompter") && waiting == Some(super::presenter::Continue::Button) && errors.is_empty();
            let msg = format!("läuft {}, Text {prompt:?}, wartet auf {:?}, Fehler {errors:?}", app.script_playing(), waiting.map(|w| w.name()));
            if ok { Ok(msg) } else { Err(msg) }
        }),
    )
}

/// "Weiter" is clicked: the second text is shown, the script runs its last pause and ends, and the
/// teleprompter is cleared.
fn teleprompter_released(app: &mut App) -> (Vec<Event>, Check) {
    // something is selected: a click of the person's on the empty drawing would take it away — but
    // from "Weiter" on the script has the window again, and their click is held back
    let selection = app.edit.selection.clone();
    // the "Weiter" button of the teleprompter window (its rect is not registered for a synthetic
    // click, so the self-test releases through the same path the button takes)
    app.teleprompter_release_for_test();
    app.script_open = false;
    let empty = app.canvas_rect.left_top() + Vec2::new(30.0, 30.0);
    let button = |pressed| Event::PointerButton { pos: empty, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    let mut events = vec![Event::PointerMoved(empty), button(true), button(false)];
    events.extend(let_frames_pass(app, 180));
    (
        events,
        Box::new(move |app: &App| {
            let errors: Vec<String> = app.script.log.iter().filter(|l| l.error).map(|l| l.text.clone()).collect();
            let second = app.script.log.iter().any(|l| l.text.starts_with("teleprompt") && l.line_no == 3);
            let msg = format!("läuft {}, Text {:?}, wartet {:?}, zweiter Text gesetzt {second}, Fehler {errors:?}, Auswahl {:?} (vorher {selection:?}, der Klick der Person blieb draußen)", app.script_playing(), app.presenter.prompt, app.presenter.waiting.map(|w| w.name()), app.edit.selection);
            let ok = !app.script_playing() && app.presenter.prompt.is_none() && app.presenter.waiting.is_none() && second && errors.is_empty() && app.edit.selection == selection && !selection.is_empty() && !app.presenter.hand;
            if ok { Ok(msg) } else { Err(msg) }
        }),
    )
}
