//! A navigation command's guidance in place of entries, after it read the index
//! (SPEC-ting-server rule 53).

use super::{print_graph_json, write_answer_end};
use ::cli_support::{Glyphs, PLAIN_COLORS};
use ::tool_support::completeness::state_end_lines;
use serde_json::{json, Map, Value};
use std::io::Write;

pub(in crate::nav_commands) fn guidance_answer(
    line: impl FnOnce(&Glyphs) -> Result<String, String>,
    glyphs: &Glyphs,
    members: Map<String, Value>,
    json: bool,
    out: &mut dyn Write,
) -> Result<i32, String> {
    let written = if json {
        let line = line(&Glyphs { colors: PLAIN_COLORS, ..*glyphs })?;
        let message = json!(line.trim_end_matches('\n'));
        let mut object = Map::from_iter([("message".to_string(), message)]);
        object.extend(members);
        print_graph_json(&Value::Object(object), out)
    } else {
        write_answer_end(&line(glyphs)?, &state_end_lines(&Value::Object(members)), out)
    };
    written.map(|()| 0).map_err(|error| error.to_string())
}
