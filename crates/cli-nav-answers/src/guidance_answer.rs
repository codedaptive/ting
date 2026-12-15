//! A navigation command's guidance in place of entries, after it read the index
//! (SPEC-ting-server rule 53).

use super::print_graph_json::print_graph_json;
use super::state_member_lines::state_member_lines;
use super::write_answer_end::write_answer_end;
use ::cli_support_terminal::{Glyphs, PLAIN_COLORS};
use serde_json::{json, Map, Value};
use std::io::Write;

/// Writes the guidance `line` (built by `line` with the glyphs given to it) and the state `members`
/// the answer ends with (`state_members`); status 0. Text: the line, one blank line, then the end
/// lines (`state_member_lines`). `json`: one object of `message` (the line without its trailing
/// newlines) and then `members`. The JSON line is built with plain colours, since an escape code
/// is not part of a message a program reads. A failed `line` or write is the command's failure.
pub fn guidance_answer(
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
        write_answer_end(&line(glyphs)?, &state_member_lines(&Value::Object(members)), out)
    };
    written.map(|()| 0).map_err(|error| error.to_string())
}
