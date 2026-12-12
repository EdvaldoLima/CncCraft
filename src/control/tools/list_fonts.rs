//! `list_fonts`: the fonts a text can be set in — the built-in one, the built-in single-line fonts
//! and the installed families with their styles.

use crate::app::App;
use crate::control::tool::{spec, string, Args, Tool, ToolResult};
use serde_json::{json, Value};

pub struct ListFonts;

impl Tool for ListFonts {
    fn name(&self) -> &'static str {
        "list_fonts"
    }
    fn returns(&self) -> &'static str {
        "JSON {\"built_in\", \"single_line\": [name], \"families\": [{\"family\", \"styles\": [{\"font\", \"style\", \"weight\", \"italic\"}]}]}."
    }
    fn spec(&self) -> Value {
        spec(
            self.name(),
            "List the fonts a text can be set in: the built-in font, the built-in single-line fonts (letters of open strokes, for engraving along the line; one style each) and every installed font family with its styles (regular, bold, italic …). `search` keeps the fonts whose name contains it.",
            json!({
                "search": string("Only fonts whose name contains this (any case)."),
            }),
            &[],
        )
    }
    fn call(&self, app: &mut App, _ctx: &egui::Context, args: &Value) -> ToolResult {
        ToolResult::ok(app.agent_list_fonts(Args(args).str("search")))
    }
}
