//! What is wrong in a document, in one list anyone can read: every formula that can't be worked
//! out or gives a size that can't be, every toolpath that would cut wrong, every plugin that
//! failed. Each entry says how bad it is and what it is about, so the window that shows the
//! entries can point at those parts and each part can carry a badge.
//!
//! The list is never stored: [`Document::issues`] works it out from the document as it is, so an
//! entry goes away by itself as soon as its cause is mended.
//!
//! An **error** means the document can't be milled as it is: no G-code is made while there is
//! one. A **warning** only tells; a cut deeper than the material, for one, may well be meant.

use crate::document::Document;
use crate::transform::to_gcode;
use shape_edit::calc::{self, CalcError};
use shape_edit::{Dim, Guid};

/// How bad an entry is. Ordered: an error outweighs a warning.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    /// Worth knowing; nothing is held back.
    Warning,
    /// The document can't be milled so: no G-code is made.
    Error,
}

/// A part of the document an entry is about.
#[derive(Clone, Debug, PartialEq)]
pub enum Subject {
    Shape(Guid),
    /// One size of a shape (its dimension label), given as a formula.
    ShapeSize(Guid, Dim),
    /// A distance relation, by its place in the document's list.
    Distance(usize),
    /// A toolpath, by its place in the document's list.
    Toolpath(usize),
    Guide(Guid),
    Variable(String),
}

/// One thing that is wrong.
#[derive(Clone, Debug, PartialEq)]
pub struct Issue {
    pub severity: Severity,
    /// What is wrong, in the language in use.
    pub text: String,
    /// The parts it is about (none for the job as a whole).
    pub about: Vec<Subject>,
}

impl Issue {
    fn error(text: String, about: Vec<Subject>) -> Issue {
        Issue { severity: Severity::Error, text, about }
    }

    fn warning(text: String, about: Vec<Subject>) -> Issue {
        Issue { severity: Severity::Warning, text, about }
    }
}

/// The worst of the entries about `subject`, and how many there are; `None` when there are none.
pub fn worst_about(issues: &[Issue], subject: &Subject) -> Option<(Severity, usize)> {
    let about: Vec<&Issue> = issues.iter().filter(|i| i.about.contains(subject)).collect();
    about.iter().map(|i| i.severity).max().map(|s| (s, about.len()))
}

/// Whether any entry is an error.
pub fn any_error(issues: &[Issue]) -> bool {
    issues.iter().any(|i| i.severity == Severity::Error)
}

/// The reason a formula could not be worked out, in the language in use (the calculator itself
/// only knows what went wrong).
pub fn calc_message(e: &CalcError) -> String {
    match e {
        CalcError::Syntax => t!("ungültige Formel"),
        CalcError::Unknown(n) => t!("Unbekannte Variable: %{name}", name = n),
        CalcError::MissingBrace => t!("Fehlende '}' nach dem Namen der Variablen"),
        CalcError::Cycle(n) => t!("„%{name}“ hängt von sich selbst ab", name = n),
        CalcError::NotFinite => t!("kein endliches Ergebnis"),
        CalcError::TooDeep => t!("Formel zu tief verschachtelt (höchstens %{max} Ebenen)", max = shape_edit::calc::MAX_DEPTH),
    }
}

fn dim_name(dim: Dim) -> String {
    match dim {
        Dim::Width => t!("Breite"),
        Dim::Height => t!("Höhe"),
        Dim::Diameter => t!("Durchmesser"),
        Dim::Radius => t!("Radius"),
        Dim::TextHeight => t!("Schrifthöhe"),
    }
}

/// What is wrong with the formula `expr` of `what` ("„Profil 1“: Schnitttiefe"): it can't be
/// worked out, or its value is not one `ok` takes (`need` says what it must be).
/// The formulas checked so are all lengths: their value is shown in the document's unit.
fn formula(what: &str, expr: &str, vars: &shape_edit::Resolved, ok: impl Fn(f64) -> bool, need: &str) -> Option<String> {
    match calc::eval_len(expr, vars) {
        Err(e) => Some(t!("%{what} „%{expr}“ – %{why}", what = what, expr = expr, why = calc_message(&e))),
        Ok(v) if !ok(v) => Some(t!("%{what} „%{expr}“ ergibt %{value} – %{need}", what = what, expr = expr, value = calc::Lookup::unit(vars).len(v), need = need)),
        Ok(_) => None,
    }
}

impl Document {
    /// Everything that is wrong in the document now, errors and warnings, in a fixed order:
    /// variables, shapes, relations, construction lines, patterns, toolpaths.
    pub fn issues(&self) -> Vec<Issue> {
        let vars = &self.derived.vars_resolved;
        let positive = t!("muss größer als 0 sein");
        let not_negative = t!("darf nicht negativ sein");
        let mut out = Vec::new();
        for v in &self.vars.list {
            if let Some(e) = vars.error(&v.name) {
                out.push(Issue::error(t!("Variable „%{name}“: %{why}", name = v.name, why = calc_message(e)), vec![Subject::Variable(v.name.clone())]));
            }
        }
        for item in &self.shapes {
            // WHY lazy: this runs every frame; most shapes have nothing to say
            let owner = || t!(item.shape.label());
            let about = || vec![Subject::Shape(item.id)];
            // a size that can't be is not taken: the shape keeps the one it had
            for (dim, expr) in &item.bound {
                if let Some(text) = formula(&format!("{}: {}", owner(), dim_name(*dim)), expr, vars, |v| v > 0.0 && v.is_finite(), &positive) {
                    out.push(Issue::error(text, vec![Subject::Shape(item.id), Subject::ShapeSize(item.id, *dim)]));
                }
            }
            for expr in item.corner_formulas() {
                if let Some(text) = formula(&format!("{}: {}", owner(), t!("Eckradius")), expr, vars, |v| v >= 0.0, &not_negative) {
                    out.push(Issue::error(text, about()));
                }
            }
            if let Some((_, problem)) = self.derived.plugin_problems.get(&item.id) {
                out.push(Issue::error(t!("%{owner}: das Plugin kann die Form nicht zeichnen – %{why}", owner = owner(), why = problem.message), about()));
            }
            if let shape_edit::Shape::Text(text) = &item.shape {
                let missing: String = text.missing().into_iter().collect();
                if !missing.is_empty() {
                    out.push(Issue::warning(t!("%{owner}: die Schrift hat kein Zeichen für „%{chars}“, dort bleibt eine Lücke", owner = owner(), chars = missing), about()));
                }
            }
        }
        for (i, c) in self.cons.distances.iter().enumerate() {
            let mut about = vec![Subject::Distance(i)];
            about.extend([c.from.shape(), c.to.shape()].into_iter().filter(|id| *id != shape_edit::constraints::PLATE).map(Subject::Shape));
            if let Some(text) = formula(&t!("Abstand"), &c.expr, vars, |v| v > 0.0, &positive) {
                out.push(Issue::error(text, about));
            }
        }
        for o in &self.cons.offsets {
            if o.expr.is_empty() {
                continue;
            }
            if let Some(text) = formula(&t!("Versatz"), &o.expr, vars, |v| v.abs() >= 1e-6, &t!("darf nicht 0 sein")) {
                out.push(Issue::error(text, vec![Subject::Shape(o.source), Subject::Shape(o.ghost)]));
            }
        }
        for g in &self.guides {
            let Some(expr) = &g.expr else { continue };
            if let Err(e) = calc::eval(expr, vars) {
                out.push(Issue::error(t!("Hilfslinie „%{expr}“ – %{why}", expr = expr, why = calc_message(&e)), vec![Subject::Guide(g.id)]));
            }
        }
        for p in &self.patterns {
            let about = vec![Subject::Shape(p.source)];
            if let Some(e) = p.formulas().into_iter().find_map(|t| calc::eval(t.trim().trim_end_matches('=').trim(), vars).err()) {
                out.push(Issue::error(t!("Muster: %{why}", why = calc_message(&e)), about));
            } else if p.pieces(vars).is_some_and(|n| n > crate::document::MAX_CELLS) {
                out.push(Issue::error(t!("Muster: mehr als %{max} Kopien", max = crate::document::MAX_CELLS), about));
            }
        }
        if let Err(text) = to_gcode::check(&self.job, &[]) {
            out.push(Issue::error(text, vec![]));
        }
        for (i, tp) in self.toolpaths.iter().enumerate() {
            let about = || vec![Subject::Toolpath(i)];
            let owner = format!("„{}“", tp.name);
            // WHY an error: a depth that can't be worked out keeps the old one, which may cut far
            // too deep after the material got thinner
            if let Some(expr) = &tp.start_expr {
                if let Some(text) = formula(&format!("{owner}: {}", t!("Starttiefe")), expr, vars, |v| v >= 0.0, &not_negative) {
                    out.push(Issue::error(text, about()));
                }
            }
            if let Some(expr) = &tp.cut_expr {
                if let Some(text) = formula(&format!("{owner}: {}", t!("Schnitttiefe")), expr, vars, |v| v > 0.0, &positive) {
                    out.push(Issue::error(text, about()));
                }
            }
            if to_gcode::check(&self.job, &[]).is_ok() {
                if let Err(text) = to_gcode::check(&self.job, &[tp]) {
                    out.push(Issue::error(text, about()));
                }
            }
            if !tp.open_shapes.is_empty() {
                let n = tp.open_shapes.len();
                let which = if n == 1 { t!("eine offene Form") } else { t!("%{n} offene Formen", n = n) };
                let text = t!("%{owner}: %{which} – %{kind} fräst nur geschlossene Formen. Schließen Sie sie (Verbinden) oder nehmen Sie eine Nut", owner = owner, which = which, kind = tp.strategy.label());
                let mut about = about();
                about.extend(tp.open_shapes.iter().copied().map(Subject::Shape));
                out.push(Issue::error(text, about));
            }
            for w in &tp.problems {
                out.push(Issue::warning(format!("{owner}: {w}"), about()));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toolpath::default_toolpath;
    use crate::tools::ToolLibrary;
    use shape_edit::{Item, Rect, Shape, Variables};

    fn with_variable(name: &str, expr: &str) -> Document {
        let mut doc = Document::default();
        let mut vars = Variables::default();
        vars.set(name, expr);
        doc.vars = vars;
        doc.resolve_vars(&mut vec![]);
        doc
    }

    #[test]
    fn a_depth_formula_below_zero_is_an_error_about_its_toolpath() {
        let mut doc = with_variable("d", "18");
        let mut tp = default_toolpath("profile", &ToolLibrary::load(), &doc.job, vec![]);
        tp.cut_expr = Some("d - 30".into());
        doc.toolpaths.push(tp);
        let issues = doc.issues();
        let depth: Vec<&Issue> = issues.iter().filter(|i| i.text.contains("d - 30")).collect();
        assert_eq!(depth.len(), 1, "{issues:?}");
        assert_eq!(depth[0].severity, Severity::Error);
        assert!(depth[0].text.contains("-12"), "{}", depth[0].text);
        assert_eq!(worst_about(&issues, &Subject::Toolpath(0)).map(|(s, _)| s), Some(Severity::Error));
        assert!(any_error(&issues));
    }

    #[test]
    fn a_depth_formula_that_can_not_be_worked_out_is_an_error() {
        let mut doc = Document::default();
        let mut tp = default_toolpath("profile", &ToolLibrary::load(), &doc.job, vec![]);
        tp.start_expr = Some("gibtsnicht".into());
        doc.toolpaths.push(tp);
        let issues = doc.issues();
        assert!(issues.iter().any(|i| i.severity == Severity::Error && i.text.contains("gibtsnicht") && i.about == vec![Subject::Toolpath(0)]), "{issues:?}");
    }

    #[test]
    fn a_size_formula_that_gives_no_size_is_an_error_about_its_shape() {
        let mut doc = with_variable("b", "10");
        let mut item = Item::new(Guid::from(7), Shape::Rect(Rect::new([0.0, 0.0], 20.0, 20.0)));
        item.bound = vec![(Dim::Width, "b - 25".into()), (Dim::Height, "b * 2".into())];
        doc.shapes.push(item);
        let issues = doc.issues();
        assert_eq!(issues.len(), 1, "only the width is wrong: {issues:?}");
        assert_eq!((issues[0].severity, issues[0].about.clone()), (Severity::Error, vec![Subject::Shape(Guid::from(7)), Subject::ShapeSize(Guid::from(7), Dim::Width)]));
    }

    #[test]
    fn a_letter_the_font_lacks_is_a_warning_about_the_text() {
        let mut doc = Document::default();
        doc.shapes.push(Item::new(Guid::from(3), Shape::Text(shape_edit::Text::new([0.0, 0.0], "Preis 5 😀", 10.0))));
        let issues = doc.issues();
        assert_eq!(issues.len(), 1, "{issues:?}");
        assert_eq!((issues[0].severity, issues[0].about.clone()), (Severity::Warning, vec![Subject::Shape(Guid::from(3))]));
        assert!(issues[0].text.contains('😀'), "{}", issues[0].text);
    }

    #[test]
    fn a_broken_variable_is_an_error_about_it() {
        let doc = with_variable("x", "2 *");
        let issues = doc.issues();
        assert_eq!(issues.len(), 1, "{issues:?}");
        assert_eq!(issues[0].about, vec![Subject::Variable("x".into())]);
    }

    #[test]
    fn a_standing_spindle_is_an_error_and_a_cut_into_the_spoilboard_only_a_warning() {
        let mut doc = Document::default();
        let mut tp = default_toolpath("profile", &ToolLibrary::load(), &doc.job, vec![]);
        tp.problems = vec!["zu tief".into()];
        doc.toolpaths.push(tp.clone());
        assert_eq!(worst_about(&doc.issues(), &Subject::Toolpath(0)), Some((Severity::Warning, 1)));
        assert!(!any_error(&doc.issues()), "a warning alone holds nothing back");
        doc.toolpaths[0].tool.rpm = 0;
        assert_eq!(worst_about(&doc.issues(), &Subject::Toolpath(0)), Some((Severity::Error, 2)));
    }

    #[test]
    fn a_closed_outline_opened_later_is_an_error_about_its_toolpath_and_shape() {
        let mut doc = Document::default();
        let square = vec![[0.0, 0.0], [40.0, 0.0], [40.0, 40.0], [0.0, 40.0]];
        doc.shapes.push(Item::new(Guid::from(4), Shape::Path(shape_edit::Path::new(square.clone(), true))));
        for kind in ["pocket", "profile"] {
            doc.toolpaths = vec![default_toolpath(kind, &ToolLibrary::load(), &doc.job, vec![Guid::from(4)])];
            doc.shapes[0].shape = Shape::Path(shape_edit::Path::new(square.clone(), true));
            doc.toolpaths[0].compute(&doc.job, &doc.shapes);
            assert!(!any_error(&doc.issues()), "{kind}: {:?}", doc.issues());
            doc.shapes[0].shape = Shape::Path(shape_edit::Path::new(square.clone(), false));
            doc.toolpaths[0].compute(&doc.job, &doc.shapes);
            let issues = doc.issues();
            let open: Vec<&Issue> = issues.iter().filter(|i| i.severity == Severity::Error && i.about.contains(&Subject::Shape(Guid::from(4)))).collect();
            assert_eq!(open.len(), 1, "{kind}: {issues:?}");
            assert!(open[0].about.contains(&Subject::Toolpath(0)), "{:?}", open[0]);
        }
    }

    #[test]
    fn a_sound_document_has_no_issues() {
        let mut doc = with_variable("b", "10");
        let mut item = Item::new(Guid::from(1), Shape::Rect(Rect::new([0.0, 0.0], 20.0, 20.0)));
        item.bound = vec![(Dim::Width, "b".into())];
        doc.shapes.push(item);
        let mut tp = default_toolpath("profile", &ToolLibrary::load(), &doc.job, vec![Guid::from(1)]);
        tp.cut_expr = Some("platte_d".into());
        doc.toolpaths.push(tp);
        assert_eq!(doc.issues(), vec![]);
    }
}
