//! The `callees` command, read in one state of the index (SPEC-ting-server rules 53, 54 and 56).

use cli_nav_support::{answer_stale_layer, js_slice_end, NavArgs};
use cli_nav_render::{graph_json, print_graph_text};
use cli_nav_answers::{guidance_answer, not_found_line, print_graph_json, state_member_lines, state_members, suggested_names, unsettled_answer, write_answer_end};
use cli_nav_traversal::{read_graph_answer, GraphAnswer};
use ::cli_support::Glyphs;
use ::server_core::projects::ProjectHandle;
use ::shared::FileRecord;
use ::store::StateRead;
use ::tool_support::completeness::{stale_files, state_completeness, used_records};
use ::tool_support::project::IndexedProject;
use serde_json::Value;
use std::io::Write;
use std::path::Path;

/// Reads the callees answer (`read_graph_answer`) and the records of the files it uses in one state
/// of the index (for a symbol not found, the search's names instead: `suggested_names`), then
/// names the state and the used files that differ on disk. Callees are not a rule 45 answer, so
/// the only completeness is rule 56's `incomplete-index` alone, from an unfinished or unrecorded
/// index (`state_completeness`); from a finished one there is none. Text: the fork's callees
/// text, or `not_found_line` over those names for a symbol not found, then one blank line and the
/// end lines (`state_member_lines`: that completeness line, `Stale:` lines, then `Index:` lines).
/// `--json`: `graph_json`'s object with that `completeness`, `indexState` and, when any,
/// `staleFiles` appended (`state_members`); for a symbol
/// not found, one object of `message` (the not-found line without its newline, in plain colours)
/// and those members (`guidance_answer`). A read that never settled answers as the tool does: the
/// `cut-short` completeness and the last states (`unsettled_answer`). A read that failed over an
/// overlay layer not caught up over its base's new revision answers the guidance naming that layer,
/// with no completeness of its own, callees not being a rule 45 answer (`answer_stale_layer`;
/// rule 11). Any other store error, or a failed search, is the command's failure.
pub(super) fn callees_answer(
    project: &IndexedProject,
    root: &Path,
    options: &NavArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> Result<i32, String> {
    let json = options.options.contains_key("--json");
    let symbol = options.positionals[0].as_str();
    let read = project.read_state(|p| {
        let Some((answer, _)) = read_graph_answer(p, root, "callees", options)? else {
            return Ok((Err(suggested_names(p, symbol)), Vec::new()));
        };
        let used = used_files(p, &answer);
        Ok((Ok(answer), used))
    });
    let read = match read {
        Ok(read) => read,
        Err(error) => return answer_stale_layer(project, false, json, &error, out).map(|()| 0),
    };
    let (found, used, states) = match read {
        StateRead::Read { value: (found, used), states } => (found, used, states),
        StateRead::Unsettled { states } => return unsettled_answer(&states, json, out),
    };
    let stale = stale_files(ProjectHandle::root(project), &used);
    let members = state_members(state_completeness(&states).as_ref(), &states, &stale);
    let answer = match found {
        Ok(answer) => answer,
        Err(names) => {
            let names = names?;
            let line = |glyphs: &Glyphs| Ok(not_found_line(symbol, &names, glyphs));
            return guidance_answer(line, glyphs, members, json, out);
        }
    };
    let written = if json {
        let mut value = graph_json(&answer);
        if let Value::Object(object) = &mut value {
            object.extend(members);
        }
        print_graph_json(&value, out)
    } else {
        let mut body = Vec::new();
        print_graph_text(&answer, glyphs, &mut body).map_err(|error| error.to_string())?;
        let end = state_member_lines(&Value::Object(members));
        write_answer_end(&String::from_utf8_lossy(&body), &end, out)
    };
    written.map_err(|error| error.to_string())?;
    Ok(0)
}

/// The records of the files the answer uses, as `callees` counts them: the definitions'
/// files, then the files of the callees each definition shows within the limit.
fn used_files(project: &IndexedProject, answer: &GraphAnswer<'_>) -> Vec<FileRecord> {
    let definitions = answer.collected.iter().flat_map(|entry| &entry.group);
    let shown = answer
        .collected
        .iter()
        .flat_map(|entry| &entry.nodes[..js_slice_end(entry.nodes.len(), answer.number)]);
    used_records(project, definitions.chain(shown).map(|node| node.file_path.as_str()))
}
