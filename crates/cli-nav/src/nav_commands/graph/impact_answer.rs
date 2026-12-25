//! The `impact` command, answered by the `impact` tool's handler.

use super::super::support::NavArgs;
use super::{
    impact_depth, impact_graph_answer, not_found_line, print_graph_json, print_graph_text,
    suggested_names, write_answer_end,
};
use ::cli_support::Glyphs;
use ::tool_nav::handlers::impact::handle_impact;
use ::tool_support::completeness::state_end_lines;
use ::tool_support::project::IndexedProject;
use serde_json::{json, Map, Value};
use std::io::Write;

pub(super) fn impact_answer(
    project: &IndexedProject,
    options: &NavArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> Result<i32, String> {
    let symbol = options.positionals[0].as_str();
    let file = options.options.get("--file").map(String::as_str);
    let mut args = Map::new();
    args.insert("symbol".into(), json!(symbol));
    args.insert("format".into(), json!("json"));
    // A finite depth is a whole number from 1 to 10; NaN does not parse and leaves the tool its default.
    if let Ok(depth) = impact_depth(options.options.get("--depth").map(String::as_str)).to_string().parse::<u32>() {
        args.insert("depth".into(), json!(depth));
    }
    if let Some(file) = file {
        args.insert("file".into(), json!(file));
    }
    let result = handle_impact(project, &args, None);
    let text: String = result.content.into_iter().map(|item| item.text).collect();
    if result.is_error {
        return Err(text);
    }
    let json = options.options.contains_key("--json");
    let value: Value = match serde_json::from_str(&text) {
        Ok(value) => value,
        Err(_) if json => return out.write_all(format!("{text}\n").as_bytes()).map(|()| 0).map_err(|e| e.to_string()),
        Err(error) => return Err(error.to_string()),
    };
    if json {
        print_graph_json(&value, out).map_err(|error| error.to_string())?;
        return Ok(0);
    }
    let end = state_end_lines(&value);
    let written = match value.get("definitions").and_then(Value::as_array) {
        None => out.write_all(end.as_bytes()),
        Some(definitions) if definitions.is_empty() => {
            let names = suggested_names(project, symbol)?;
            write_answer_end(&not_found_line(symbol, &names, glyphs), &end, out)
        }
        Some(_) => {
            let mut body = Vec::new();
            print_graph_text(&impact_graph_answer(&value, symbol, file), glyphs, &mut body)
                .map_err(|error| error.to_string())?;
            write_answer_end(&String::from_utf8_lossy(&body), &end, out)
        }
    };
    written.map_err(|error| error.to_string())?;
    Ok(0)
}
