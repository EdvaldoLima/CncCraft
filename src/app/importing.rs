//! Bringing drawings in from files of other programs (see `crate::import`), and reading them from
//! disk again when the file changed. Every imported shape remembers its file (`Item::source`).

use shape_edit::Guid;
use super::{App, ViewMode};
use crate::import;
use shape_edit::{Shape, Source};
use std::path::{Path, PathBuf};
use crate::app::tooltip::{Tip, WithTip};

pub(in crate::app) fn file_dialog() -> rfd::FileDialog {
    let mut dialog = rfd::FileDialog::new();
    for format in import::FORMATS {
        dialog = dialog.add_filter(t!(format.description), format.extensions);
    }
    dialog
}

/// Read the shapes of a file (`fresh`, as they lie in the file) back into every item that came from
/// `file`, copies too, each by its number in the file, at the offset it was imported with. The items
/// keep their ids; one whose number the file no longer has is removed, a number no item has is added.
/// `new_file` is where the file is now (it may have been looked up again). `fresh_layers` is the
/// file's layer of each shape (empty for a format without layers): a shape the file gained goes to
/// the layer of the program a shape from the same layer of the file is on.
fn reload_items(items: &mut Vec<shape_edit::Item>, file: &str, new_file: &str, format: &str, fresh: &[Shape], fresh_layers: &[String], mut new_id: impl FnMut() -> Guid) {
    let group: Vec<usize> = (0..items.len()).filter(|&i| items[i].source.as_ref().is_some_and(|s| s.file == file)).collect();
    let Some(&first) = group.first() else { return };
    let (layer, groups) = (items[first].layer, items[first].groups.clone());
    // WHY: bounds can't tell a turn or a mirror, so the shape is first turned back the way it
    // lies in the file; moving and scaling are read there, and the turn is done again after
    let placing_of = |item: &shape_edit::Item| -> Option<Placement> {
        let source = item.source.as_ref()?;
        let placing = match (source.was, source.unorient(&item.shape).bounds()) {
            (Some(was), Some(now)) => Placing::between(was, now),
            _ => Placing::moved(source.offset),
        };
        Some(Placement { placing, source: source.clone() })
    };
    // a shape the file gained goes where the first one's went
    let Some(first_placing) = placing_of(&items[first]) else { return };
    let mut present = vec![false; fresh.len()];
    let mut gone = Vec::new();
    // which layer of the program each layer of the file went to (#68)
    let mut layer_for: Vec<(&str, u32)> = Vec::new();
    for &i in &group {
        let Some(placing) = placing_of(&items[i]) else { continue };
        let item = &mut items[i];
        let Some(old) = item.source.clone() else { continue };
        if old.index < fresh.len() {
            present[old.index] = true;
            if let Some(name) = fresh_layers.get(old.index).filter(|n| !layer_for.iter().any(|(m, _)| m == n)) {
                layer_for.push((name, item.layer));
            }
            // moved and sized as before: what holds it (its sizes, its relations) still does
            item.shape = placing.apply(&fresh[old.index]);
            item.source = Some(Source { file: new_file.to_string(), format: format.to_string(), was: bounds(&fresh[old.index]), ..old });
        } else {
            gone.push(item.id);
        }
    }
    for index in (0..fresh.len()).filter(|&k| !present[k]) {
        let mut item = shape_edit::Item::new(new_id(), first_placing.apply(&fresh[index]));
        item.layer = fresh_layers.get(index).and_then(|name| layer_for.iter().find(|(m, _)| m == name)).map_or(layer, |&(_, l)| l);
        item.groups = groups.clone();
        item.source = Some(Source { index, was: bounds(&fresh[index]), file: new_file.to_string(), format: format.to_string(), ..first_placing.source.clone() });
        items.push(item);
    }
    items.retain(|s| !gone.contains(&s.id));
}

/// For each of `names` (the layer in the file of each shape) the vector layer of that name, made
/// when there is none (#68); one that is locked is not drawn into, a new one is made beside it.
fn layers_named(layers: &mut crate::layers::Layers, names: &[String]) -> Vec<u32> {
    // WHY: making the layers for an import is no reason to change which layer is being drawn on
    let active = layers.active;
    let mut found: Vec<(&str, u32)> = Vec::new();
    let mut ids = Vec::new();
    for name in names {
        let id = match found.iter().find(|(n, _)| n == name) {
            Some(&(_, id)) => id,
            None => {
                let usable = layers.list.iter().find(|l| l.name.eq_ignore_ascii_case(name) && l.behavior.can_place_vectors() && !l.locked).map(|l| l.id);
                let id = usable.unwrap_or_else(|| layers.add(name));
                // a switched-off layer is switched on, so what comes in does not vanish
                layers.set_visible(id, true);
                found.push((name, id));
                id
            }
        };
        ids.push(id);
    }
    layers.active = active;
    ids
}

/// The bounds of all the shapes together.
fn drawing_bounds(shapes: &[Shape]) -> Option<(shape_edit::Pt, shape_edit::Pt)> {
    shapes.iter().filter_map(Shape::bounds).reduce(|(a, b), (c, d)| ([a[0].min(c[0]), a[1].min(c[1])], [b[0].max(d[0]), b[1].max(d[1])]))
}

/// How much of the view a drawing made to fit it takes, at most, either way.
const FIT: f64 = 0.6;

/// A shape's bounds, as a source keeps them.
fn bounds(shape: &Shape) -> Option<[shape_edit::Pt; 2]> {
    shape.bounds().map(|(lo, hi)| [lo, hi])
}

/// How a shape of the file was put into the drawing since: moved and scaled (`placing`, read in
/// the file's orientation), then turned and mirrored as its source remembers.
struct Placement {
    placing: Placing,
    source: Source,
}

impl Placement {
    fn apply(&self, shape: &Shape) -> Shape {
        self.source.orient(&self.placing.apply(shape))
    }
}

/// How a shape of the file was moved, and scaled about its lower left corner.
struct Placing {
    from: shape_edit::Pt,
    to: shape_edit::Pt,
    scale: [f64; 2],
}

impl Placing {
    /// From the bounds it had in the file to those it has now.
    fn between(was: [shape_edit::Pt; 2], now: (shape_edit::Pt, shape_edit::Pt)) -> Placing {
        let scale = |axis: usize| {
            let (a, b) = (was[1][axis] - was[0][axis], now.1[axis] - now.0[axis]);
            if a > 1e-9 { b / a } else { 1.0 }
        };
        Placing { from: was[0], to: now.0, scale: [scale(0), scale(1)] }
    }

    /// A drawing with `bounds` put into the middle of `view`; when it is to `fit`, made as big as
    /// takes [`FIT`] of the view, keeping its proportions.
    fn into_view(bounds: (shape_edit::Pt, shape_edit::Pt), view: (shape_edit::Pt, shape_edit::Pt), fit: bool) -> Placing {
        let (lo, hi) = bounds;
        let size = [hi[0] - lo[0], hi[1] - lo[1]];
        let room = [view.1[0] - view.0[0], view.1[1] - view.0[1]];
        let scale = if fit {
            let each = |axis: usize| if size[axis] > 1e-9 { FIT * room[axis] / size[axis] } else { f64::INFINITY };
            Some(each(0).min(each(1))).filter(|s| s.is_finite() && *s > 0.0).unwrap_or(1.0)
        } else {
            1.0
        };
        let middle = [(view.0[0] + view.1[0]) / 2.0, (view.0[1] + view.1[1]) / 2.0];
        Placing { from: lo, to: [middle[0] - size[0] * scale / 2.0, middle[1] - size[1] * scale / 2.0], scale: [scale, scale] }
    }

    /// Only moved, by `offset` (a source from before `was`).
    fn moved(offset: shape_edit::Pt) -> Placing {
        Placing { from: [0.0, 0.0], to: offset, scale: [1.0, 1.0] }
    }

    fn apply(&self, shape: &Shape) -> Shape {
        shape.translated(-self.from[0], -self.from[1]).scaled([0.0, 0.0], self.scale[0], self.scale[1]).translated(self.to[0], self.to[1])
    }
}

impl App {
    /// An import button: pick a file of the format called `name`, then bring its drawing in.
    pub(super) fn import_dialog(&mut self, name: &str) {
        let Some(format) = import::FORMATS.iter().find(|f| f.name == name) else { return };
        let dialog = rfd::FileDialog::new().add_filter(t!(format.description), format.extensions);
        // the self-test must never open a native file window: nobody would close it
        if self.selftest.is_some() {
            return;
        }
        self.ask_file(dialog, super::file_ask::Ask::One, |app, path| app.import_file(&path));
    }

    /// In the properties: where the selection came from, when it all came from one file, and the
    /// button to read that file again.
    pub(super) fn import_section(&mut self, ui: &mut egui::Ui) {
        let chosen: Vec<&Source> = self.doc.shapes.iter().filter(|s| self.edit.selection.contains(&s.id)).filter_map(|s| s.source.as_ref()).collect();
        let Some(first) = chosen.first().copied().cloned() else { return };
        if chosen.len() != self.edit.selection.len() || chosen.iter().any(|s| s.file != first.file) {
            return;
        }
        let name = Path::new(&first.file).file_name().map_or_else(|| first.file.clone(), |n| n.to_string_lossy().into_owned());
        crate::props::section(ui, &t!("%{format}-Import", format = first.format));
        ui.label(egui::RichText::new(&name).color(crate::theme::muted())).tip(&Tip::new(name.clone(), first.file.clone()));
        if ui.button(t!("Neu von Platte laden")).tip(&Tip::new(t!("Neu von Platte laden"), t!("Liest die Datei noch einmal ein und ersetzt die importierten Formen"))).clicked() {
            self.reload_import(&first.file, None);
        }
    }

    /// Put the shapes of a file into the drawing, selected, each remembering the file. A DXF that
    /// names no unit or has more than one layer first opens the window that asks how to read it.
    pub(super) fn import_file(&mut self, path: &Path) {
        if import::format_of(path).is_some_and(|f| f.name == "DXF") {
            let scan = match std::fs::read(path).map_err(|e| e.to_string()).and_then(|bytes| import::dxf::scan(&bytes)) {
                Ok(scan) => scan,
                Err(e) => return self.error_toast(t!("Import fehlgeschlagen: %{e}", e = e)),
            };
            // WHY ask only then (#66, #68): a file in a named unit on one layer has nothing to choose
            if scan.unit.is_none() || scan.layers.len() > 1 {
                self.dxf_ask = Some(super::dialogs::DxfAsk::new(path, scan, self.doc.job.inches));
                return;
            }
        }
        self.import_with(path, &import::dxf::Options::default(), false);
    }

    /// Put the shapes of a file into the drawing as `opts` say; `as_layers`: each on the layer of
    /// the program named like its layer in the file (made when there is none).
    pub(in crate::app) fn import_with(&mut self, path: &Path, opts: &import::dxf::Options, as_layers: bool) {
        let (format, imp) = match import::read_file_with(path, opts) {
            Ok(r) => r,
            Err(e) => return self.error_toast(t!("Import fehlgeschlagen: %{e}", e = e)),
        };
        if imp.shapes.is_empty() {
            return self.error_toast(t!("In der %{format}-Datei wurde nichts Übernehmbares gefunden", format = format.name));
        }
        // into the middle of what is in view (of the plate, without a window)
        let view = self.in_view().unwrap_or(([0.0, 0.0], [self.doc.job.width, self.doc.job.height]));
        let Some(placing) = drawing_bounds(&imp.shapes).map(|b| Placing::into_view(b, view, format.fits_view)) else { return };
        let source = Source { unit_mm: opts.scale, skip_layers: opts.skip.clone(), ..Source::new(path.to_string_lossy(), format.name, 0, None) };
        self.push_undo();
        let layer_of = if as_layers { layers_named(&mut self.doc.layers, &imp.layers) } else { Vec::new() };
        let mut ids = Vec::new();
        for (index, shape) in imp.shapes.iter().enumerate() {
            let id = self.add_shape(placing.apply(shape));
            if let Some(item) = self.doc.shapes.iter_mut().find(|s| s.id == id) {
                item.source = Some(Source { index, was: bounds(shape), ..source.clone() });
                if let Some(&layer) = layer_of.get(index) {
                    item.layer = layer;
                }
            }
            ids.push(id);
        }
        // everything the file brought in is one group, even a single shape (a rectangle of four
        // lines comes in as one curve): it moves and scales as one, "Gruppe auflösen" takes it
        // apart, and a shape the file gains later joins it
        let group = self.new_id();
        for item in self.doc.shapes.iter_mut().filter(|s| ids.contains(&s.id)) {
            item.groups.push(group);
        }
        self.start_page = false;
        self.mode = ViewMode::TwoD;
        self.edit.selection = ids;
    }

    /// The part of the drawing in view (mm), when there is a window.
    pub(super) fn in_view(&self) -> Option<(shape_edit::Pt, shape_edit::Pt)> {
        let r = self.canvas_rect;
        // the start page or the 3D view show no part of the drawing
        if self.start_page || self.mode != ViewMode::TwoD || !self.fitted || !r.is_positive() || !r.is_finite() {
            return None;
        }
        let (a, b) = (self.to_mm(r.left_top()), self.to_mm(r.right_bottom()));
        Some(([a[0].min(b[0]), a[1].min(b[1])], [a[0].max(b[0]), a[1].max(b[1])]))
    }

    /// Read the file `file` of an import once more (or, after "Datei suchen", the file `from`) and
    /// read its shapes back into every shape that came from it (copies too), each by its number
    /// in the file. The shapes keep their ids, so toolpaths cutting them stay attached; a shape
    /// the file no longer has is removed, one the drawing lacks is added.
    pub(super) fn reload_import(&mut self, file: &str, from: Option<PathBuf>) {
        let path = from.unwrap_or_else(|| PathBuf::from(file));
        if !path.exists() {
            self.import_missing = Some(file.to_string());
            return;
        }
        // read as at the import: in the unit chosen then, without the layers left out then
        let Some(opts) = self.doc.shapes.iter().find_map(|s| s.source.as_ref().filter(|src| src.file == file)).map(|src| import::dxf::Options { scale: src.unit_mm, skip: src.skip_layers.clone() }) else { return };
        let (format, imp) = match import::read_file_with(&path, &opts) {
            Ok(r) => r,
            Err(e) => return self.error_toast(t!("Neu laden fehlgeschlagen: %{e}", e = e)),
        };
        if imp.shapes.is_empty() {
            return self.error_toast(t!("Die %{format}-Datei enthält nichts Übernehmbares mehr, die Zeichnung blieb unverändert", format = format.name));
        }
        self.push_undo();
        self.import_missing = None;
        let mut shapes = std::mem::take(&mut self.doc.shapes);
        reload_items(&mut shapes, file, &path.to_string_lossy(), format.name, &imp.shapes, &imp.layers, || self.new_id());
        self.doc.shapes = shapes;
        self.edit.retain_existing(&self.doc.shapes);
        self.recompute_all();
        self.sim = None;
        if let Some(ctx) = &self.egui_ctx {
            let name = path.file_name().map_or_else(|| path.to_string_lossy().into_owned(), |n| n.to_string_lossy().into_owned());
            crate::widgets::toast::post(ctx, t!("„%{name}“ neu geladen", name = name));
        }
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    use shape_edit::{Circle, Item};

    fn imported(id: Guid, index: usize, r: f64, file: &str) -> Item {
        let mut item = Item::new(id, Circle::new([0.0, 0.0], r));
        item.source = Some(Source { offset: [100.0, 0.0], ..Source::new(file, "DXF", index, None) });
        item
    }

    fn fresh(radii: &[f64]) -> Vec<Shape> {
        radii.iter().map(|&r| Circle::new([1.0, 2.0], r).into()).collect()
    }

    fn radius(item: &Item) -> f64 {
        let Shape::Circle(c) = &item.shape else { panic!("a circle") };
        c.radius
    }

    #[test]
    fn a_reload_reads_every_shape_of_the_file_back_by_its_number() {
        let mut items = vec![imported(Guid::from(1), 0, 1.0, "/a.dxf"), imported(Guid::from(2), 1, 2.0, "/a.dxf"), Item::new(Guid::from(3), Circle::new([0.0, 0.0], 9.0)), imported(Guid::from(4), 0, 1.0, "/b.dxf")];
        reload_items(&mut items, "/a.dxf", "/a.dxf", "DXF", &fresh(&[10.0, 20.0]), &[], || unreachable!());
        assert_eq!(items.iter().map(|i| i.id).collect::<Vec<_>>(), vec![Guid::from(1), Guid::from(2), Guid::from(3), Guid::from(4)], "ids stay");
        assert_eq!((radius(&items[0]), radius(&items[1])), (10.0, 20.0));
        assert_eq!(radius(&items[2]), 9.0, "a shape of the person's own is left alone");
        assert_eq!(radius(&items[3]), 1.0, "so is one from another file");
        let Shape::Circle(c) = &items[0].shape else { panic!() };
        assert_eq!(c.center, [101.0, 2.0], "put at the offset of the import");
    }

    #[test]
    fn a_reload_keeps_a_turned_and_mirrored_shape_turned_and_mirrored_and_undistorted() {
        use shape_edit::{Editable, Flip, Path};
        // an L, so a turn or a mirror shows: 100 wide, 50 high, the notch at the top right
        let ell = |w: f64| -> Shape { Path::new(vec![[0.0, 0.0], [w, 0.0], [w, 25.0], [w / 2.0, 25.0], [w / 2.0, 50.0], [0.0, 50.0]], true).into() };
        let mut item = Item::new(Guid::from(1), ell(100.0).translated(10.0, 10.0));
        item.source = Some(Source::new("/l.dxf", "DXF", 0, bounds(&ell(100.0))));
        // turned a quarter, mirrored top ↔ bottom (as the app does it), then moved
        let mut item = item.rotated([60.0, 35.0], 90.0);
        item.shape = item.shape.mirrored([0.0, 0.0], Flip::Vertical).translated(200.0, 300.0);
        item.source.as_mut().unwrap().flipped(Flip::Vertical);
        let before = item.shape.clone();
        let mut items = vec![item];
        // the same file again: nothing moves, nothing is stretched
        reload_items(&mut items, "/l.dxf", "/l.dxf", "DXF", &[ell(100.0)], &[], || unreachable!());
        let close = |a: &Shape, b: &Shape| {
            let (Shape::Path(a), Shape::Path(b)) = (a, b) else { panic!("paths") };
            a.points.iter().zip(&b.points).all(|(p, q)| (p[0] - q[0]).abs() < 1e-9 && (p[1] - q[1]).abs() < 1e-9)
        };
        assert!(close(&items[0].shape, &before), "{:?}\n{:?}", items[0].shape, before);
        // the L got longer in the file (120): turned, it grows upright, its width stays 50
        reload_items(&mut items, "/l.dxf", "/l.dxf", "DXF", &[ell(120.0)], &[], || unreachable!());
        let (lo, hi) = items[0].shape.bounds().unwrap();
        assert!(((hi[0] - lo[0]) - 50.0).abs() < 1e-9 && ((hi[1] - lo[1]) - 120.0).abs() < 1e-9, "{lo:?} {hi:?}");
    }

    #[test]
    fn turning_and_mirroring_is_remembered_as_one_mirror_and_one_turn() {
        let mut s = Source::new("/a.dxf", "DXF", 0, None);
        s.turned(90.0);
        s.flipped(shape_edit::Flip::Horizontal);
        assert_eq!((s.turn, s.flip), (270.0, true));
        s.flipped(shape_edit::Flip::Vertical);
        assert_eq!((s.turn, s.flip), (270.0, false), "both mirrors together are a half turn: 90 + 180");
        let p: Shape = shape_edit::Path::new(vec![[1.0, 2.0], [3.0, 5.0]], false).into();
        assert_eq!(s.unorient(&s.orient(&p)).bounds().map(|(a, b)| [a[0].round(), a[1].round(), b[0].round(), b[1].round()]), Some([1.0, 2.0, 3.0, 5.0]));
    }

    #[test]
    fn a_copy_is_read_back_too() {
        let mut items = vec![imported(Guid::from(1), 0, 1.0, "/a.dxf"), imported(Guid::from(7), 0, 1.0, "/a.dxf")];
        reload_items(&mut items, "/a.dxf", "/a.dxf", "DXF", &fresh(&[5.0]), &[], || unreachable!());
        assert_eq!(items.len(), 2, "the copy is not taken for a leftover");
        assert!(items.iter().all(|i| radius(i) == 5.0));
    }

    #[test]
    fn shapes_the_file_lost_go_and_new_ones_come() {
        let mut items = vec![imported(Guid::from(1), 0, 1.0, "/a.dxf"), imported(Guid::from(2), 1, 2.0, "/a.dxf")];
        reload_items(&mut items, "/a.dxf", "/a.dxf", "DXF", &fresh(&[5.0]), &[], || unreachable!());
        assert_eq!(items.iter().map(|i| i.id).collect::<Vec<_>>(), vec![Guid::from(1)], "number 1 is gone from the file");

        items[0].groups = vec![Guid::from(5)];
        let mut next = 10;
        reload_items(&mut items, "/a.dxf", "/a.dxf", "DXF", &fresh(&[5.0, 6.0, 7.0]), &[], || {
            next += 1;
            Guid::from(next)
        });
        assert_eq!(items.iter().map(|i| i.id).collect::<Vec<_>>(), vec![Guid::from(1), Guid::from(11), Guid::from(12)]);
        assert_eq!(items[2].source.as_ref().map(|s| s.index), Some(2));
        let Shape::Circle(c) = &items[2].shape else { panic!() };
        assert_eq!(c.center, [101.0, 2.0], "where the others of the file went");
        assert_eq!(items[2].groups, vec![Guid::from(5)], "a shape the file gained joins the group of the import");
    }

    #[test]
    fn a_reload_keeps_where_the_drawing_was_moved_and_how_big_it_was_made_and_what_holds_it() {
        use shape_edit::{Dim, Path};
        let square = |s: f64| -> Shape { Path::new(vec![[0.0, 0.0], [s, 0.0], [s, s], [0.0, s]], true).into() };
        // imported at 0/0, 10 wide; then moved to 50/20 and made twice as big, its width tied to a variable
        let mut item = Item::new(Guid::from(1), square(20.0).translated(50.0, 20.0));
        item.source = Some(Source::new("/a.svg", "SVG", 0, Some([[0.0, 0.0], [10.0, 10.0]])));
        item.bound = vec![(Dim::Width, "breite".into())];
        let mut items = vec![item];
        // the same file again: nothing changes
        reload_items(&mut items, "/a.svg", "/a.svg", "SVG", &[square(10.0)], &[], || unreachable!());
        assert_eq!(items[0].shape.bounds(), Some(([50.0, 20.0], [70.0, 40.0])));
        // the square grew to 12 in the file: it grows from where it stands, at the same scale
        reload_items(&mut items, "/a.svg", "/a.svg", "SVG", &[square(12.0)], &[], || unreachable!());
        assert_eq!(items[0].shape.bounds(), Some(([50.0, 20.0], [74.0, 44.0])));
        assert_eq!(items[0].bound, vec![(Dim::Width, "breite".to_string())], "its width stays tied");
        assert_eq!(items[0].id, Guid::from(1), "so do the relations on it");
    }

    #[test]
    fn a_drawing_comes_into_the_middle_of_the_view_and_a_picture_is_made_to_fit_it() {
        use shape_edit::Path;
        let line: Shape = Path::new(vec![[0.0, 0.0], [10.0, 5.0]], false).into();
        let view = ([100.0, 50.0], [200.0, 150.0]);
        // true sizes: only moved, its middle on the view's
        let moved = Placing::into_view(line.bounds().unwrap(), view, false).apply(&line);
        assert_eq!(moved.bounds(), Some(([145.0, 97.5], [155.0, 102.5])));
        // a picture: six tenths of the view's width, its proportions kept
        let fitted = Placing::into_view(line.bounds().unwrap(), view, true).apply(&line);
        let (lo, hi) = fitted.bounds().unwrap();
        assert!((hi[0] - lo[0] - 60.0).abs() < 1e-9 && (hi[1] - lo[1] - 30.0).abs() < 1e-9, "{lo:?} {hi:?}");
        assert!(((lo[0] + hi[0]) / 2.0 - 150.0).abs() < 1e-9 && ((lo[1] + hi[1]) / 2.0 - 100.0).abs() < 1e-9);
        // a straight level line still fits by its length
        let level: Shape = Path::new(vec![[0.0, 0.0], [10.0, 0.0]], false).into();
        let (lo, hi) = Placing::into_view(level.bounds().unwrap(), view, true).apply(&level).bounds().unwrap();
        assert!((hi[0] - lo[0] - 60.0).abs() < 1e-9);
    }

    #[test]
    fn each_layer_of_the_file_goes_to_the_layer_of_its_name_made_when_there_is_none() {
        let mut layers = crate::layers::Layers::default();
        let kontur = layers.add("Kontur");
        let gesperrt = layers.add("Bohrungen");
        layers.set_locked(gesperrt, true);
        layers.set_visible(kontur, false);
        layers.activate(1);
        let names: Vec<String> = ["kontur", "Text", "kontur", "Bohrungen"].iter().map(|s| s.to_string()).collect();
        let ids = layers_named(&mut layers, &names);
        assert_eq!(ids[0], kontur, "found by its name, whatever the case");
        assert_eq!(ids[2], kontur, "the same layer again");
        assert!(![1, kontur, gesperrt].contains(&ids[1]), "Text is made");
        assert_eq!(layers.name(ids[1]), "Text");
        assert!(ids[3] != gesperrt, "a locked layer is not drawn into");
        assert!(layers.is_visible(kontur), "a layer that gets shapes is switched on");
        assert_eq!(layers.active, 1, "the layer drawn on stays the same");
    }

    #[test]
    fn a_shape_the_file_gained_goes_to_the_layer_of_the_others_from_its_layer() {
        let mut items = vec![imported(Guid::from(1), 0, 1.0, "/a.dxf"), imported(Guid::from(2), 1, 2.0, "/a.dxf")];
        items[0].layer = 4;
        items[1].layer = 9;
        let layers: Vec<String> = ["Kontur", "Text", "Text", "Neu"].iter().map(|s| s.to_string()).collect();
        let mut next = 10;
        reload_items(&mut items, "/a.dxf", "/a.dxf", "DXF", &fresh(&[1.0, 2.0, 3.0, 4.0]), &layers, || {
            next += 1;
            Guid::from(next)
        });
        assert_eq!(items.iter().map(|i| i.layer).collect::<Vec<_>>(), vec![4, 9, 9, 4], "a layer of the file not met yet goes where the first shape is");
    }

    #[test]
    fn a_shape_the_file_gained_is_read_like_the_others() {
        let mut items = vec![imported(Guid::from(1), 0, 1.0, "/a.dxf")];
        if let Some(s) = items[0].source.as_mut() {
            s.unit_mm = Some(25.4);
            s.skip_layers = vec!["Maße".into()];
        }
        reload_items(&mut items, "/a.dxf", "/a.dxf", "DXF", &fresh(&[1.0, 2.0]), &[], || Guid::from(5));
        let source = items[1].source.as_ref().unwrap();
        assert_eq!((source.index, source.unit_mm, source.skip_layers.clone()), (1, Some(25.4), vec!["Maße".to_string()]));
    }

    #[test]
    fn a_file_found_elsewhere_becomes_the_new_source() {
        let mut items = vec![imported(Guid::from(1), 0, 1.0, "/alt.dxf")];
        reload_items(&mut items, "/alt.dxf", "/neu/ort.dxf", "DXF", &fresh(&[3.0]), &[], || unreachable!());
        assert_eq!(items[0].source.as_ref().map(|s| s.file.as_str()), Some("/neu/ort.dxf"));
    }
}
