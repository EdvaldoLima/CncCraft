//! Shapes plugins draw: when they are placed, and again when their values change — also by way of a
//! variable. When a plugin is missing or fails, its shapes stay as they are.

use super::*;
use cnc_plugins::{Plugin, Problem};
use shape_edit::{Generated, Outline, Pt, Shape, Values};
use std::collections::BTreeMap;

/// The plugins that are there, by their key.
pub type Plugins = BTreeMap<String, Plugin>;

/// What went wrong, and (when it got that far) with which values: those are not tried again.
pub type Problems = BTreeMap<Guid, (Option<Values>, Problem)>;

impl Document {
    /// Let the plugin `key` draw with `values`, its zero point at `at`. Returns the new shape's id.
    pub fn add_generated(&mut self, key: &str, values: Values, at: Pt) -> Result<Guid, Problem> {
        // the defaults are taken over now: those of a later version of the plugin don't change the shape
        let defaults = self.derived.plugins.get(key).into_iter().flat_map(|p| &p.params).map(|p| (p.id.clone(), p.default.clone()));
        let values: Values = defaults.chain(values).collect();
        let (drawn, outlines) = self.plugin_draws(key, &values)?;
        let id = Guid::new();
        let mut item = Item::new(id, Generated { plugin: key.into(), values, drawn, outlines, origin: at, rotation: 0.0, mirrored: false });
        item.layer = self.layers.active;
        self.shapes.push(item);
        Ok(id)
    }

    /// Draw the shape `id` with other values. When that fails it stays as it is, values and all.
    pub fn set_generated_values(&mut self, id: Guid, values: Values) -> Result<(), Problem> {
        let Some(key) = self.generated(id).map(|g| g.plugin.clone()) else { return Ok(()) };
        let (drawn, outlines) = self.plugin_draws(&key, &values)?;
        if let Some(g) = self.generated_mut(id) {
            (g.values, g.drawn, g.outlines) = (values, drawn, outlines);
        }
        self.derived.plugin_problems.remove(&id);
        Ok(())
    }

    /// The plugins shapes of this document are drawn by that are not there (a file passed on to
    /// someone without them), each once, in order.
    pub fn missing_plugins(&self) -> Vec<String> {
        let mut keys: Vec<String> = self.all_generated().into_iter().map(|(_, g)| g.plugin).filter(|k| !self.derived.plugins.contains_key(k)).collect();
        keys.sort();
        keys.dedup();
        keys
    }

    /// The shapes the plugin `key` draws; pattern copies are left out, they follow their source.
    pub fn shapes_of_plugin(&self, key: &str) -> Vec<Guid> {
        self.all_generated().into_iter().filter(|(id, g)| g.plugin == key && self.pattern_of_child(*id).is_none()).map(|(id, _)| id).collect()
    }

    /// Draw every shape of the plugin `key` again, after its file changed. Nothing else does that:
    /// opening a project with a newer plugin must not change what is milled.
    pub fn redraw_plugin(&mut self, key: &str) {
        for (id, g) in self.all_generated() {
            if g.plugin == key {
                if let Err(problem) = self.set_generated_values(id, g.values.clone()) {
                    // WHY with the values it failed with: those are the ones the shape is drawn
                    // with, and `sync_generated` keeps a problem with exactly them (#45)
                    let tried = self.derived.plugins.get(key).and_then(|p| p.worked_out(&g.values, &self.derived.vars_resolved).ok());
                    self.derived.plugin_problems.insert(id, (tried, problem));
                }
            }
        }
    }

    /// Let the shapes follow their values: drawn again where a formula gives something else now.
    /// Returns whether a shape changed.
    pub fn sync_generated(&mut self) -> bool {
        let all = self.all_generated();
        self.derived.plugin_problems.retain(|id, _| all.iter().any(|(i, _)| i == id));
        let mut changed = false;
        for (id, g) in all {
            let Some(plugin) = self.derived.plugins.get(&g.plugin) else {
                // WHY: the shape keeps the outlines saved with it and is milled as it was last
                // drawn; the problem tells why it no longer follows its values
                self.derived.plugin_problems.insert(id, (None, missing_plugin(&g.plugin)));
                continue;
            };
            // a field the plugin got since is no reason to draw again: only those it was drawn with
            let values = match plugin.worked_out(&g.values, &self.derived.vars_resolved) {
                Ok(values) => values,
                Err(problem) => {
                    self.derived.plugin_problems.insert(id, (None, problem));
                    continue;
                }
            };
            if g.drawn.iter().all(|(k, v)| values.get(k).is_none_or(|now| now == v)) {
                // back to what is drawn: a problem with other values, or with a formula that works
                // out again, is over (#45); one the plugin has with exactly these values stays
                if self.derived.plugin_problems.get(&id).is_some_and(|(tried, _)| tried.as_ref() != Some(&values)) {
                    self.derived.plugin_problems.remove(&id);
                }
                continue;
            }
            if self.derived.plugin_problems.get(&id).is_some_and(|(tried, _)| tried.as_ref() == Some(&values)) {
                continue;
            }
            match drawn_by(plugin, &values) {
                Ok(outlines) => {
                    if let Some(g) = self.generated_mut(id) {
                        (g.drawn, g.outlines) = (values, outlines);
                    }
                    self.derived.plugin_problems.remove(&id);
                    changed = true;
                }
                Err(problem) => drop(self.derived.plugin_problems.insert(id, (Some(values), problem))),
            }
        }
        changed
    }

    /// Free the shape `id` from its plugin: each outline becomes an ordinary shape (a path, or a
    /// spline where it has rounded corners), the first keeping the id, the others in a group with it.
    /// Toolpaths go on cutting the same outlines. Returns the shapes now there, or why it can't be
    /// done: what is tied to a shape of several outlines would not know which of them it means.
    pub fn unlink_generated(&mut self, id: Guid) -> Result<Vec<Guid>, String> {
        let Some(g) = self.generated(id).cloned() else { return Ok(vec![id]) };
        let mut shapes = g.shapes().into_iter();
        let Some(first) = shapes.next() else { return Ok(vec![id]) };
        let rest: Vec<Shape> = shapes.collect();
        if !rest.is_empty() && self.tied(id) {
            // WHY: a pattern, an offset or a relation holds this one id, so the outlines can't
            // become shapes of their own: they stay one shape (a compound of curves) under that id
            let some_chosen = self.toolpaths.iter().any(|tp| tp.shape_ids.contains(&id) && tp.parts.iter().any(|p| p.shape == id));
            if some_chosen {
                return Err(t!("Ein Werkzeugweg fräst nur einen Teil der Umrisse, und die Form hängt an einem Muster, einem Versatz oder einer Bemaßung – erst eins davon lösen"));
            }
            let paths = std::iter::once(first).chain(rest).flat_map(|s| s.contours()).map(|c| shape_edit::Path::new(c.pts, c.closed)).collect();
            let at = self.shapes.iter().position(|s| s.id == id).expect("the shape is there");
            self.shapes[at].shape = shape_edit::Compound::new(paths).into();
            for group in self.patterns.iter().filter(|p| p.source == id).map(|p| p.group).collect::<Vec<_>>() {
                self.regenerate_pattern(group);
            }
            self.derived.plugin_problems.remove(&id);
            return Ok(vec![id]);
        }
        let at = self.shapes.iter().position(|s| s.id == id).expect("the shape is there");
        self.shapes[at].shape = first;
        let mut ids = vec![id];
        for (k, shape) in rest.into_iter().enumerate() {
            let new = Guid::new();
            // right after it: then the toolpaths take the outlines in the same order as before
            self.shapes.insert(at + 1 + k, Item { id: new, shape, ..self.shapes[at].clone() });
            ids.push(new);
        }
        if ids.len() > 1 {
            let group = Guid::new();
            for s in self.shapes.iter_mut().filter(|s| ids.contains(&s.id)) {
                s.groups.insert(0, group);
            }
        }
        for tp in self.toolpaths.iter_mut().filter(|tp| tp.shape_ids.contains(&id)) {
            let chosen: Vec<&str> = tp.parts.iter().filter(|p| p.shape == id).map(|p| p.outline.as_str()).collect();
            let now: Vec<Guid> = ids.iter().zip(&g.outlines).filter(|(_, o)| chosen.is_empty() || chosen.contains(&o.name.as_str())).map(|(i, _)| *i).collect();
            let i = tp.shape_ids.iter().position(|s| *s == id).expect("it is there");
            tp.shape_ids.splice(i..=i, now);
            tp.parts.retain(|p| p.shape != id);
        }
        for group in self.patterns.iter().filter(|p| p.source == id).map(|p| p.group).collect::<Vec<_>>() {
            self.regenerate_pattern(group);
        }
        self.derived.plugin_problems.remove(&id);
        Ok(ids)
    }

    /// Whether something else holds on to shape `id`: a pattern, an offset or a relation.
    fn tied(&self, id: Guid) -> bool {
        use shape_edit::Constrains;
        let c = &self.cons;
        let lists: [Vec<Vec<Guid>>; 6] = [
            c.distances.iter().map(Constrains::shapes).collect(),
            c.aligns.iter().map(Constrains::shapes).collect(),
            c.on_lines.iter().map(Constrains::shapes).collect(),
            c.tangents.iter().map(Constrains::shapes).collect(),
            c.text_fits.iter().map(Constrains::shapes).collect(),
            c.offsets.iter().map(Constrains::shapes).collect(),
        ];
        lists.iter().flatten().any(|ids| ids.contains(&id)) || self.patterns.iter().any(|p| p.source == id) || self.pattern_of_child(id).is_some()
    }

    /// The shape `id`, when a plugin draws it.
    pub fn generated(&self, id: Guid) -> Option<&Generated> {
        self.shapes.iter().find(|s| s.id == id).and_then(|s| match &s.shape {
            Shape::Generated(g) => Some(g),
            _ => None,
        })
    }

    fn generated_mut(&mut self, id: Guid) -> Option<&mut Generated> {
        self.shapes.iter_mut().find(|s| s.id == id).and_then(|s| match &mut s.shape {
            Shape::Generated(g) => Some(g),
            _ => None,
        })
    }

    fn all_generated(&self) -> Vec<(Guid, Generated)> {
        self.shapes.iter().filter_map(|s| Some((s.id, self.generated(s.id)?.clone()))).collect()
    }

    fn plugin_draws(&self, key: &str, values: &Values) -> Result<(Values, Vec<Outline>), Problem> {
        let plugin = self.derived.plugins.get(key).ok_or_else(|| missing_plugin(key))?;
        let values = plugin.worked_out(values, &self.derived.vars_resolved)?;
        let outlines = drawn_by(plugin, &values)?;
        Ok((values, outlines))
    }
}

fn missing_plugin(key: &str) -> Problem {
    Problem { message: t!("Das Plugin „%{name}“ ist nicht da – die Form bleibt, wie sie zuletzt gezeichnet wurde", name = key), line: None }
}

fn drawn_by(plugin: &Plugin, values: &Values) -> Result<Vec<Outline>, Problem> {
    let outlines = plugin.draw(values)?;
    if outlines.is_empty() {
        return Err(Problem { message: t!("Das Plugin zeichnet nichts"), line: None });
    }
    Ok(outlines)
}

#[cfg(test)]
mod tests {
    use super::*;
    use shape_edit::{constraints, Anchor, Editable, Flip, Value};

    const PLATE: &str = r#"export default {
      name: "Platte",
      params: {
        width: { label: "Breite", type: "length", default: 40, min: 1, max: 500 },
        hole: { label: "Loch", type: "bool", default: true },
      },
      draw({ width, hole }, cad) {
        cad.polygon("plate", [[-width / 2, -10], [width / 2, -10], [width / 2, 10], [-width / 2, 10]]);
        if (hole) cad.polygon("hole", [[-2, -2], [2, -2], { x: 2, y: 2, tension: 0.2 }, [-2, 2]]);
        if (width === 13) throw new Error("thirteen");
      },
    };"#;

    /// A plate with holes.
    fn sign() -> Plugins {
        Plugins::from([("sign".to_string(), Plugin::load(include_str!("../../../cnc-plugins/testdata/sign.js")).unwrap())])
    }

    /// A document with these plugins.
    fn with(plugins: Plugins) -> Document {
        let mut doc = Document::default();
        doc.derived.plugins = std::sync::Arc::new(plugins);
        doc
    }

    #[test]
    fn a_shape_whose_plugin_is_missing_keeps_its_outlines_and_names_the_problem() {
        let mut doc = doc();
        let id = doc.add_generated("plate", width(Value::Number(40.0)), [0.0, 0.0]).unwrap();
        let outlines = doc.generated(id).unwrap().outlines.clone();
        // the file goes to someone without the plugin
        let mut there = Document::from_file(&doc.to_file().unwrap()).unwrap();
        assert_eq!(there.missing_plugins(), vec!["plate".to_string()]);
        there.vars.list.push(shape_edit::Variable { name: "w".into(), expr: "50".into(), comment: String::new() });
        there.settle();
        let problem = &there.derived.plugin_problems.get(&id).expect("a problem is recorded").1;
        assert!(problem.message.contains("plate"), "{}", problem.message);
        assert_eq!(there.generated(id).unwrap().outlines, outlines, "it stays as it was last drawn");
    }

    #[test]
    fn the_shapes_of_a_plugin_are_found_by_its_key() {
        let mut doc = doc();
        let a = doc.add_generated("plate", width(Value::Number(40.0)), [0.0, 0.0]).unwrap();
        let b = doc.add_generated("plate", width(Value::Number(30.0)), [50.0, 0.0]).unwrap();
        assert_eq!(doc.shapes_of_plugin("plate"), vec![a, b]);
        assert!(doc.shapes_of_plugin("gear").is_empty());
    }

    fn doc() -> Document {
        let mut doc = Document::default();
        std::sync::Arc::make_mut(&mut doc.derived.plugins).insert("plate".into(), Plugin::load(PLATE).unwrap());
        doc
    }

    fn width(w: Value) -> Values {
        Values::from([("width".to_string(), w)])
    }

    /// Left and right end of the first shape.
    fn ends(doc: &Document) -> (f64, f64) {
        let (lo, hi) = doc.shapes[0].bounds().expect("bounds");
        (lo[0], hi[0])
    }

    fn near(a: (f64, f64), b: (f64, f64)) -> bool {
        (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6
    }

    #[test]
    fn it_is_one_shape_where_it_is_placed() {
        let mut doc = doc();
        doc.add_generated("plate", Values::new(), [100.0, 50.0]).unwrap();
        assert_eq!(doc.shapes.len(), 1);
        assert!(near(ends(&doc), (80.0, 120.0)), "{:?}", ends(&doc));
        assert_eq!(doc.shapes[0].outlines().len(), 2);
        assert!(doc.add_generated("nothing", Values::new(), [0.0, 0.0]).is_err());
        assert!(doc.add_generated("plate", width(Value::Number(0.0)), [0.0, 0.0]).is_err(), "below its least");
        assert_eq!(doc.shapes.len(), 1, "what failed leaves nothing behind");
    }

    #[test]
    fn other_values_keep_the_id_the_place_and_the_mirroring() {
        let mut doc = doc();
        let id = doc.add_generated("plate", Values::new(), [100.0, 50.0]).unwrap();
        doc.shapes[0] = doc.shapes[0].translated(7.0, 3.0);
        doc.shapes[0].shape = doc.shapes[0].shape.mirrored([100.0, 0.0], Flip::Horizontal);
        doc.set_generated_values(id, width(Value::Number(60.0))).unwrap();
        assert!(near(ends(&doc), (63.0, 123.0)) && doc.shapes[0].id == id, "{:?}", ends(&doc));
        assert!(doc.generated(id).unwrap().mirrored);
        let before = doc.shapes.clone();
        assert!(doc.set_generated_values(id, width(Value::Number(13.0))).is_err());
        assert!(doc.set_generated_values(id, width(Value::Number(501.0))).is_err());
        assert!(doc.shapes == before, "refused values change nothing");
    }

    #[test]
    fn a_default_and_a_field_may_use_the_board_and_the_plugin_sees_only_the_number() {
        const THICK: &str = r#"export default {
          name: "Brett",
          params: { thick: { label: "Dicke", type: "length", default: "platte_d" }, wide: { label: "Breite", type: "length", default: 10 } },
          draw({ thick, wide }, cad) {
            if (typeof thick !== "number" || typeof wide !== "number") throw new Error("not a number");
            cad.polygon("board", [[0, 0], [wide, 0], [wide, thick], [0, thick]]);
          },
        };"#;
        let mut doc = with(Plugins::from([("brett".to_string(), Plugin::load(THICK).unwrap())]));
        doc.job.thickness = 18.0;
        doc.settle();
        let id = doc.add_generated("brett", Values::from([("wide".to_string(), Value::formula("platte_b / 10"))]), [0.0, 0.0]).unwrap();
        let size = |doc: &Document| doc.shapes[0].bounds().map(|(lo, hi)| (hi[0] - lo[0], hi[1] - lo[1])).unwrap();
        assert_eq!(size(&doc), (doc.job.width / 10.0, 18.0));
        assert_eq!(doc.generated(id).unwrap().values["thick"], Value::formula("platte_d"), "the field keeps the formula");
        // a thicker board: the shape follows
        doc.job.thickness = 12.0;
        doc.settle();
        assert_eq!(size(&doc).1, 12.0);
    }

    #[test]
    fn a_formula_follows_its_variable_also_when_that_is_renamed_or_removed() {
        let mut doc = doc();
        doc.vars.set("breite", "30");
        doc.settle();
        let id = doc.add_generated("plate", width(Value::formula("breite * 2")), [0.0, 0.0]).unwrap();
        doc.vars.set("breite", "40");
        doc.settle();
        assert!(near(ends(&doc), (-40.0, 40.0)), "{:?}", ends(&doc));
        doc.vars = Default::default();
        doc.vars.set("b", "40");
        doc.resolve_vars(&mut vec![shape_edit::VarEvent::Renamed { from: "breite".into(), to: "b".into() }]);
        assert_eq!(doc.generated(id).unwrap().values["width"], Value::formula("b * 2"));
        doc.vars = Default::default();
        doc.resolve_vars(&mut vec![shape_edit::VarEvent::Removed("b".into())]);
        assert_eq!(doc.generated(id).unwrap().values["width"], Value::Number(80.0));
        assert!(near(ends(&doc), (-40.0, 40.0)) && doc.derived.plugin_problems.is_empty());
    }

    #[test]
    fn values_it_can_not_draw_keep_the_shape_and_are_told() {
        let mut doc = doc();
        doc.vars.set("b", "30");
        doc.settle();
        let id = doc.add_generated("plate", width(Value::formula("b")), [0.0, 0.0]).unwrap();
        for bad in ["13", "900"] {
            doc.vars.set("b", bad);
            doc.settle();
            assert!(near(ends(&doc), (-15.0, 15.0)) && doc.derived.plugin_problems.contains_key(&id), "{bad}");
        }
        for (value, half) in [("50", 25.0), ("13", 25.0), ("50", 25.0)] {
            doc.vars.set("b", value);
            doc.settle();
            assert!(near(ends(&doc), (-half, half)), "{value}");
        }
        assert!(doc.derived.plugin_problems.is_empty(), "back to what is drawn");
    }

    #[test]
    fn a_formula_that_fails_and_comes_back_to_what_is_drawn_leaves_no_problem() {
        // #45: the variable's expression cleared (an error), then typed again as it was
        let mut doc = doc();
        doc.vars.set("b", "30");
        doc.settle();
        let id = doc.add_generated("plate", width(Value::formula("b")), [0.0, 0.0]).unwrap();
        doc.vars.set("b", "");
        doc.settle();
        assert!(doc.derived.plugin_problems.contains_key(&id), "the formula can't be worked out");
        doc.vars.set("b", "30");
        doc.settle();
        assert!(doc.derived.plugin_problems.is_empty(), "back to what is drawn: {:?}", doc.derived.plugin_problems);
        assert!(near(ends(&doc), (-15.0, 15.0)));
    }

    #[test]
    fn an_edited_plugin_that_fails_with_the_values_drawn_keeps_saying_so() {
        let mut doc = doc();
        let id = doc.add_generated("plate", Values::new(), [0.0, 0.0]).unwrap();
        let failing = PLATE.replace("if (width === 13)", "if (width === 40)");
        std::sync::Arc::make_mut(&mut doc.derived.plugins).insert("plate".into(), Plugin::load(&failing).unwrap());
        doc.redraw_plugin("plate");
        doc.settle();
        assert!(doc.derived.plugin_problems.contains_key(&id), "the plugin fails with the very values the shape is drawn with");
        assert!(near(ends(&doc), (-20.0, 20.0)), "the shape stays as it was");
    }

    #[test]
    fn without_the_plugin_it_stays_and_it_is_saved_whole() {
        let mut doc = doc();
        doc.settle();
        doc.add_generated("plate", width(Value::formula("platte_b")), [10.0, 20.0]).unwrap();
        let before = ends(&doc);
        let back: Vec<Item> = serde_json::from_str(&serde_json::to_string(&doc.shapes).unwrap()).unwrap();
        assert!(back == doc.shapes);
        doc.derived.plugins = Default::default();
        doc.job.width = 123.0;
        doc.settle();
        assert!(near(ends(&doc), before), "no plugin, no change");
    }

    #[test]
    fn an_edited_plugin_draws_its_shapes_again_only_when_told() {
        let mut doc = doc();
        doc.add_generated("plate", Values::new(), [0.0, 0.0]).unwrap();
        let newer = PLATE.replace("[-width / 2, -10]", "[-width / 4 * extra, -10]").replace("draw({ width,", "draw({ width, extra,").replace("hole: {", "extra: { label: \"E\", type: \"number\", default: 4 },\n hole: {");
        std::sync::Arc::make_mut(&mut doc.derived.plugins).insert("plate".into(), Plugin::load(&newer).unwrap());
        doc.settle();
        assert!(near(ends(&doc), (-20.0, 20.0)), "opening a project never changes what is milled, nor does a new field");
        doc.redraw_plugin("plate");
        assert!(near(ends(&doc), (-40.0, 20.0)), "{:?}", ends(&doc));
    }

    #[test]
    fn pattern_copies_and_offsets_follow_it() {
        let mut doc = doc();
        let id = doc.add_generated("plate", Values::new(), [50.0, 50.0]).unwrap();
        let (group, ghost) = (Guid::new(), Guid::new());
        doc.shapes[0].groups.push(group);
        doc.patterns.push(Pattern { source: id, group, cols: "2".into(), rows: "1".into(), dist_x: "100".into(), dist_y: "0".into(), circular: None });
        doc.cons.offsets.push(Offset { source: id, ghost, dist: 5.0, expr: String::new() });
        doc.settle();
        doc.set_generated_values(id, width(Value::Number(60.0))).unwrap();
        doc.settle();
        let of = |f: &dyn Fn(&Item) -> bool| doc.shapes.iter().find(|s| f(s)).and_then(|s| s.bounds()).map(|(lo, hi)| (lo[0], hi[0])).unwrap();
        assert!(near(of(&|s| s.groups.contains(&group) && s.id != id), (120.0, 180.0)));
        assert!(near(of(&|s| s.id == ghost), (15.0, 85.0)));
    }

    #[test]
    fn a_distance_to_the_plate_moves_it() {
        let mut doc = doc();
        doc.job = Job { width: 300.0, height: 200.0, ..Job::default() };
        let id = doc.add_generated("plate", Values::new(), [50.0, 50.0]).unwrap();
        // from the plate's left edge to the shape's lower-left corner
        doc.cons.distances.push(shape_edit::Distance { from: Anchor::Edge(constraints::PLATE, 3), to: Anchor::Point(id, 0), axis: shape_edit::Axis::Aligned, expr: "80".into(), place: [0.0, 0.0], offset: None });
        doc.settle();
        assert!(near(ends(&doc), (80.0, 120.0)), "{:?}", ends(&doc));
        doc.set_generated_values(id, width(Value::Number(60.0))).unwrap();
        doc.settle();
        assert!(near(ends(&doc), (80.0, 140.0)), "held there with its new size: {:?}", ends(&doc));
    }

    #[test]
    fn it_reacts_to_its_values_and_stays_turned_and_mirrored() {
        // not symmetric, and mirrored once: a lost mirroring or turn shows
        const FLAG: &str = r#"export default { name: "Flag", params: { w: { label: "W", type: "length", default: 10 } },
          draw({ w }, cad) { cad.polygon("flag", [[0, 0], [w, 0], { x: w, y: 5, tension: 0.2 }, [2, 5], [2, 30], [0, 30]]); } };"#;
        let mut doc = Document::default();
        std::sync::Arc::make_mut(&mut doc.derived.plugins).insert("flag".into(), Plugin::load(FLAG).unwrap());
        doc.vars.set("w", "10");
        doc.settle();
        let place = |s: &Shape| s.mirrored([50.0, 20.0], Flip::Horizontal).rotated([0.0, 0.0], 90.0).translated(3.0, 4.0);
        doc.add_generated("flag", Values::from([("w".to_string(), Value::formula("w"))]), [60.0, 70.0]).unwrap();
        doc.shapes[0].shape = place(&doc.shapes[0].shape);
        for w in ["25", "7", "100"] {
            doc.vars.set("w", w);
            doc.settle();
            // what it has to be: drawn anew with this value, as plain curves mirrored and turned the same way
            let mut fresh = Document::default();
            std::sync::Arc::make_mut(&mut fresh.derived.plugins).insert("flag".into(), Plugin::load(FLAG).unwrap());
            fresh.add_generated("flag", Values::from([("w".to_string(), Value::Number(w.parse().unwrap()))]), [60.0, 70.0]).unwrap();
            let (is, want) = (doc.shapes[0].outlines(), place(&fresh.shapes[0].shape.to_curves()).contours());
            assert!(is[0].pts.len() == want[0].pts.len() && is[0].pts.iter().zip(&want[0].pts).all(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-9), "w = {w}");
        }
    }

    #[test]
    fn a_shape_with_several_outlines_can_be_placed_and_milled() {
        let mut doc = with(sign());
        doc.settle();
        let id = doc.add_generated("sign", Values::from([("width".to_string(), Value::formula("platte_b / 2"))]), [150.0, 100.0]).unwrap();
        assert_eq!(doc.generated(id).unwrap().values.len(), doc.derived.plugins["sign"].params.len(), "the defaults are kept with it");
        let (lo, hi) = doc.shapes[0].bounds().unwrap();
        assert!((hi[0] - lo[0] - doc.job.width / 2.0).abs() < 1e-6);
        for kind in ["profile", "cutout", "pocket", "drill"] {
            let mut tp = crate::toolpath::default_toolpath(kind, &crate::tools::ToolLibrary::load(), &doc.job, vec![id]);
            tp.compute(&doc.job, &doc.shapes);
            assert!(tp.moves.iter().any(|m| !m.rapid), "{kind}: {:?}", tp.problems);
        }
    }

    #[test]
    fn freed_from_its_plugin_it_is_cut_just_the_same() {
        use crate::toolpath::{default_toolpath, Part};
        let mut doc = with(sign());
        doc.settle();
        let other = Guid::new();
        doc.shapes.push(Item::new(other, shape_edit::Circle::new([10.0, 10.0], 3.0)));
        let id = doc.add_generated("sign", Values::new(), [100.0, 100.0]).unwrap();
        doc.shapes.rotate_right(1); // it lies before the other shape: the copies go between them
        let outer = Guid::new();
        doc.shapes[0].groups = vec![outer];
        let lib = crate::tools::ToolLibrary::load();
        let mut holes = default_toolpath("drill", &lib, &doc.job, vec![id, other]);
        holes.parts = ["hole 2", "hole 4"].iter().map(|n| Part { shape: id, outline: n.to_string() }).collect();
        doc.toolpaths = vec![holes, default_toolpath("pocket", &lib, &doc.job, vec![id]), default_toolpath("cutout", &lib, &doc.job, vec![other, id])];
        let moves = |doc: &Document| {
            doc.toolpaths.iter().map(|tp| {
                let mut tp = tp.clone();
                tp.compute(&doc.job, &doc.shapes);
                assert!(!tp.moves.is_empty(), "{:?}", tp.problems);
                (tp.problems.clone(), tp.moves.iter().map(|m| (m.to.map(|v| (v * 1e6).round() as i64), m.rapid)).collect::<Vec<_>>())
            }).collect::<Vec<_>>()
        };
        let before = moves(&doc);
        let ids = doc.unlink_generated(id).unwrap();
        assert_eq!(ids.len(), 5, "the plate and its four holes");
        assert_eq!(ids[0], id);
        assert!(doc.shapes.iter().all(|s| !matches!(s.shape, Shape::Generated(_))));
        assert!(matches!(doc.shapes[0].shape, Shape::Spline(_)), "the rounded corners stay curves");
        let freed: Vec<&Item> = doc.shapes.iter().filter(|s| ids.contains(&s.id)).collect();
        assert!(freed.iter().all(|s| s.groups.len() == 2 && s.groups[1] == outer && s.groups[0] == freed[0].groups[0]), "a group of their own, inside the one it was in");
        assert_eq!(doc.toolpaths[0].shape_ids, [ids[2], ids[4], other], "just the holes chosen");
        assert!(doc.toolpaths.iter().all(|tp| tp.parts.is_empty()));
        assert_eq!(moves(&doc), before, "the same G-code");
        assert_eq!(doc.unlink_generated(id), Ok(vec![id]), "once is enough");
    }

    #[test]
    fn a_shape_of_several_outlines_held_by_a_pattern_becomes_one_shape_of_curves() {
        let mut doc = doc();
        let id = doc.add_generated("plate", Values::new(), [0.0, 0.0]).unwrap();
        let outlines = doc.generated(id).unwrap().shapes().len();
        assert!(outlines > 1, "the plate has holes");
        let group = Guid::new();
        doc.shapes[0].groups.push(group);
        doc.patterns.push(Pattern { source: id, group, cols: "2".into(), rows: "1".into(), dist_x: "50".into(), dist_y: "0".into(), circular: None });
        doc.settle();
        assert_eq!(doc.unlink_generated(id), Ok(vec![id]), "the same id: the pattern still holds it");
        assert!(doc.shapes.iter().all(|s| matches!(&s.shape, Shape::Compound(c) if c.paths.len() >= outlines)), "source and copy, every outline kept");
        assert_eq!(doc.shapes.len(), 2);
    }

    #[test]
    fn a_shape_of_one_outline_keeps_everything_one_of_several_tied_and_partly_cut_is_left() {
        let mut doc = doc();
        let id = doc.add_generated("plate", Values::from([("hole".to_string(), Value::Bool(false))]), [0.0, 0.0]).unwrap();
        let group = Guid::new();
        doc.shapes[0].groups.push(group);
        doc.patterns.push(Pattern { source: id, group, cols: "2".into(), rows: "1".into(), dist_x: "50".into(), dist_y: "0".into(), circular: None });
        doc.settle();
        assert_eq!(doc.shapes.len(), 2);
        assert_eq!(doc.unlink_generated(id), Ok(vec![id]));
        assert!(doc.shapes.iter().all(|s| matches!(s.shape, Shape::Path(_))), "the copy follows");
        let mut doc = self::doc();
        let id = doc.add_generated("plate", Values::new(), [0.0, 0.0]).unwrap();
        doc.cons.offsets.push(shape_edit::Offset { source: id, ghost: Guid::from(99), dist: 2.0, expr: String::new() });
        // a toolpath drills only one of the holes: that choice can't survive one shape of curves
        let lib = crate::tools::ToolLibrary::load();
        let mut holes = crate::toolpath::default_toolpath("drill", &lib, &doc.job, vec![id]);
        holes.parts = vec![crate::toolpath::Part { shape: id, outline: "hole 2".into() }];
        doc.toolpaths = vec![holes];
        let before = doc.shapes.clone();
        assert!(doc.unlink_generated(id).is_err());
        assert!(doc.shapes == before);
    }

    #[test]
    fn a_toolpath_cuts_just_the_outlines_chosen() {
        use crate::toolpath::{default_toolpath, Part, Toolpath};
        let mut doc = with(sign());
        doc.settle();
        let id = doc.add_generated("sign", Values::new(), [100.0, 100.0]).unwrap();
        let job = doc.job.clone();
        let path = |kind: &str, names: &[&str]| {
            let mut tp = default_toolpath(kind, &crate::tools::ToolLibrary::load(), &job, vec![id]);
            tp.parts = names.iter().map(|n| Part { shape: id, outline: n.to_string() }).collect();
            tp
        };
        let cut = |doc: &Document, tp: &Toolpath| {
            let mut tp = doc.with_pattern_children(tp.clone());
            tp.compute(&doc.job, &doc.shapes);
            tp
        };
        // where it goes down into the material, each place once
        let places = |tp: &Toolpath| {
            let mut at: Vec<[i64; 2]> = tp.moves.iter().filter(|m| !m.rapid && m.to[2] < -0.01).map(|m| [m.to[0].round() as i64, m.to[1].round() as i64]).collect();
            at.sort();
            at.dedup();
            at
        };
        let holes = path("drill", &["hole 1", "hole 2", "hole 3", "hole 4"]);
        assert_eq!(places(&cut(&doc, &holes)), [[50, 80], [50, 120], [150, 80], [150, 120]], "the holes, and none in the middle of the plate");
        assert_eq!(places(&cut(&doc, &path("drill", &["hole 2"]))), [[150, 80]]);
        let whole = cut(&doc, &path("drill", &[]));
        assert_eq!(places(&whole).len(), 4, "without a choice the whole shape: its holes, not the plate's middle");
        assert!(!whole.problems.is_empty(), "the plate is named as not drilled");
        let around = cut(&doc, &path("cutout", &["plate"]));
        let to_a_hole = |p: &[i64; 2]| (((p[0] - 100).abs() - 50) as f64).hypot(((p[1] - 100).abs() - 20) as f64);
        assert!(places(&around).len() > 20 && places(&around).iter().all(|p| to_a_hole(p) > 9.0), "only round the plate");
        // it keeps to the outlines when the values change
        doc.set_generated_values(id, Values::from([("inset".to_string(), Value::Number(20.0))])).unwrap();
        assert_eq!(places(&cut(&doc, &holes)), [[60, 90], [60, 110], [140, 90], [140, 110]]);
        // a chosen outline that is gone is told, and nothing else is cut in its place
        doc.set_generated_values(id, Values::from([("holes".to_string(), Value::Text("two".into()))])).unwrap();
        let two = cut(&doc, &holes);
        assert_eq!(places(&two), [[50, 100], [150, 100]]);
        assert!(two.problems.iter().any(|w| w.contains("hole 3, hole 4")), "{:?}", two.problems);
        let mut curves = doc.shapes.clone();
        curves[0].shape = curves[0].shape.to_curves();
        let mut lost = holes.clone();
        lost.compute(&doc.job, &curves);
        assert!(places(&lost).is_empty() && !lost.problems.is_empty(), "never the whole shape instead");
        // a pattern's copies are cut at the same outlines
        let group = Guid::new();
        doc.shapes[0].groups.push(group);
        doc.patterns.push(Pattern { source: id, group, cols: "2".into(), rows: "1".into(), dist_x: "130".into(), dist_y: "0".into(), circular: None });
        doc.settle();
        assert_eq!(places(&cut(&doc, &holes)), [[50, 100], [150, 100], [180, 100], [280, 100]]);
        // saved with the toolpath; one without a choice is saved as before
        let back: Toolpath = serde_json::from_str(&serde_json::to_string(&holes).unwrap()).unwrap();
        assert_eq!(back.parts, holes.parts);
        assert!(!serde_json::to_string(&path("drill", &[])).unwrap().contains("parts"));
    }

    #[test]
    fn no_constraint_turns_it_into_plain_curves() {
        let mut doc = doc();
        let id = doc.add_generated("plate", Values::new(), [50.0, 50.0]).unwrap();
        for k in 0..4 {
            if let Some(mut d) = constraints::length_of(&doc.with_plate(), Anchor::Edge(id, k), [0.0, 0.0]) {
                d.expr = "99".into();
                doc.cons.distances.push(d);
            }
        }
        doc.settle();
        assert!(doc.generated(id).is_some());
        assert!(near(ends(&doc), (30.0, 70.0)), "its size is the plugin's business: {:?}", ends(&doc));
    }
}
