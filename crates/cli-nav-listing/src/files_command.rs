//! CLI-specific filtering and output for indexed files, read in one state of the index.

use cli_nav_answers::{guidance_answer, state_member_lines, state_members, write_answer_end};
use cli_nav_support::NavArgs;
use super::print_files_json::print_files_json;
use super::render_files::render_files;
use ::cli_support_terminal::Glyphs;
use ::shared_model::FileRecord;
use ::tool_protocol::ProjectHandle;
use ::shared::PROGRAM_NAME;
use graph_data::StateRead;
use ::graph_data::{LayerState, GraphError};
use ::tool_nav_files::files::glob_matches;
use ::tool_support_state::{stale_files, state_completeness, unsettled_json, unsettled_text};
use ::tool_support_folder::{
    is_outside_folder, is_partial_index, outside_folder_text, PARTIAL_INDEX_SIGN,
};
use serde_json::Value;
use std::io::Write;

/// Lists indexed records with the fork's info glyphs and text formatting
/// (`codegraph.ts:1979-2087` at `4fdda779`), distinct from the MCP tool's output. The records and the listing are read
/// in one state of the index (`ProjectHandle::read_state`; SPEC-ting-server rule 54). A set `--filter` that
/// matches nothing and lies outside the partial folder answers `outside_folder_text` in place of the no-match line.
/// Every answer ends with the state it was read from (`write_answer`). A read that never settled is `unsettled_text`
/// (`unsettled_json` under `--json`). Every answer from a partial folder is followed by `PARTIAL_INDEX_SIGN`: on
/// stderr after a JSON answer, after a blank line on stdout after a text answer.
pub fn files_command(
    project: &dyn ProjectHandle,
    options: &NavArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<i32, String> {
    let filter = options
        .options
        .get("--filter")
        .filter(|filter| !filter.is_empty())
        .map(String::as_str);
    let read = project
        .read_state(|p| listed_files(p, filter, options).map_err(Into::into))
        .map_err(|error| error.to_string())?;
    let json = options.options.contains_key("--json");
    match read {
        StateRead::Read { value, states } => {
            write_answer(project, value.as_deref(), &states, filter, options, glyphs, out)?
        }
        StateRead::Unsettled { states } => {
            let text = if json { unsettled_json(&states) } else { unsettled_text(&states) };
            writeln!(out, "{text}").map_err(|error| error.to_string())?
        }
    }
    if is_partial_index(project) {
        let signed = if json {
            writeln!(err, "{PARTIAL_INDEX_SIGN}")
        } else {
            writeln!(out, "\n{PARTIAL_INDEX_SIGN}")
        };
        signed.map_err(|error| error.to_string())?;
    }
    Ok(0)
}

/// One try of the read: the indexed records under `filter` (a path prefix) that match `--pattern` (the fork's
/// unanchored glob), in the store's order; `None` when nothing is indexed.
fn listed_files(
    project: &dyn ProjectHandle,
    filter: Option<&str>,
    options: &NavArgs,
) -> Result<Option<Vec<FileRecord>>, GraphError> {
    let all = project.graph().all_files()?;
    if all.is_empty() {
        return Ok(None);
    }
    let pattern = options
        .options
        .get("--pattern")
        .filter(|pattern| !pattern.is_empty());
    Ok(Some(
        all.into_iter()
            .filter(|file| {
                filter.is_none_or(|filter| {
                    file.path.starts_with(filter) || file.path.starts_with(&format!("./{filter}"))
                })
            })
            .filter(|file| pattern.is_none_or(|pattern| glob_matches(pattern, &file.path)))
            .collect(),
    ))
}

/// Writes the answer on `out`, ending with the state members of `states` (`state_members`, SPEC-ting-server
/// rules 53 and 56): `completeness` holding `incomplete-index` alone from an unfinished or unrecorded index
/// (`state_completeness`), the listed files that differ on disk (`stale_files`) and the index state. Nothing
/// indexed, and a `--filter` outside the partial folder, are guidance (`guidance_answer`); so is nothing matching in
/// text, while under `--json` it is the empty list. The listing is `render_files` then one blank line and the state's
/// lines (`state_member_lines`), or under `--json` the object `print_files_json` writes.
fn write_answer(
    project: &dyn ProjectHandle,
    listed: Option<&[FileRecord]>,
    states: &[LayerState],
    filter: Option<&str>,
    options: &NavArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> Result<(), String> {
    let json = options.options.contains_key("--json");
    let stale = stale_files(project, listed.unwrap_or_default());
    let members = state_members(state_completeness(states).as_ref(), states, &stale);
    let guidance = match (listed, filter) {
        (None, _) => Some(format!("No files indexed. Run \"{PROGRAM_NAME} index\" first.")),
        (Some([]), Some(filter)) if is_outside_folder(project.vcs().as_ref(), project.sources(), project.root(), filter) => Some(outside_folder_text(filter)),
        (Some([]), _) if !json => Some("No files found matching the criteria.".to_string()),
        _ => None,
    };
    if let Some(text) = guidance {
        let line = |g: &Glyphs| Ok(format!("{} {text}", g.colors.paint(g.colors.blue, g.info)));
        return guidance_answer(line, glyphs, members, json, out).map(drop);
    }
    let files: Vec<&FileRecord> = listed.unwrap_or_default().iter().collect();
    let written = if json {
        print_files_json(&files, members, out)
    } else {
        let mut body = Vec::new();
        render_files(&files, options, glyphs, &mut body).and_then(|()| {
            let end = state_member_lines(&Value::Object(members));
            write_answer_end(&String::from_utf8_lossy(&body), &end, out)
        })
    };
    written.map_err(|error| error.to_string())
}
