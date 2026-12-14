//! `answer_implementations`: lookup to output on an open project (fork 4fdda779 src/bin/codegraph.ts:2923-2998).

use cli_nav_answers::{describe_symbol_node, guidance_answer, not_found_line, state_member_lines, state_members, suggested_names, unsettled_answer, write_answer_end};
use cli_nav_support::{answer_stale_layer, NavArgs};
use super::collect_implementations::collect_implementations;
use super::implementations_depth::implementations_depth;
use super::implementations_json::implementations_json;
use super::print_implementations_text::print_implementations_text;
use super::collected_implementations::CollectedImplementations;
use super::implementations_answer::ImplementationsAnswer;
use ::cli_support::Glyphs;
use ::graph::graph::go_package::GoPackageReader;
use ::graph::graph::symbol_lookup::{group_definitions, lookup_symbol_nodes};
use ::graph::graph::type_hierarchy::{build_type_hierarchy, can_have_hierarchy};
use ::tool_protocol::ProjectHandle;
use ::shared::{FileRecord, Node};
use graph_data::StateRead;
use ::store::{StoreError};
use ::tool_support::completeness::{stale_files, state_completeness, used_records};
use ::tool_support::folder::is_outside_folder;
use ::tool_support::handlers::symbols::file_miss_note_text;
use serde_json::Value;
use std::io::Write;
use std::path::Path;

/// What the one-state read of an `implementations` answer found.
enum Found {
    /// No definition is named the symbol; the search's names for it (`suggested_names`), or why
    /// the search failed.
    Nothing(Result<Vec<String>, String>),
    /// The symbol's first definition, which no type can implement or extend.
    NotAType(Node),
    /// The types' subtypes, whether `--file` matched none of the types' files, and the records of
    /// the files the answer shows.
    Types {
        filtered_out: bool,
        collected: Vec<CollectedImplementations>,
        used: Vec<FileRecord>,
    },
}

/// Resolves the symbol to types and collects their subtypes (`build_type_hierarchy`, and the Rust
/// files' source for their test marks) in one state of the index (`read_state`;
/// SPEC-ting-server rule 54), then names that state (rule 53). Implementations are not a
/// rule 45 answer, so the only completeness is rule 56's `incomplete-index` alone, from an
/// unfinished or unrecorded index (`state_completeness`); from a finished one there is none.
/// Found: the fork's text, then one blank line, that completeness line, a `Stale:` line for each
/// file of a shown type or subtype that differs on disk, and the `Index:` lines; under `--json`
/// the fork's object with that `completeness`, `indexState` and, when any, `staleFiles` appended
/// (`state_members`). An unknown symbol or one that is not a type is guidance (`guidance_answer`): the info
/// line (for an unknown symbol `not_found_line`, over the search's names read in the same state),
/// then those end lines, or under `--json` one object of `message` and those members. A read
/// that never settled is `unsettled_answer`. A read that failed over an overlay layer not caught up
/// over its base's new revision answers the guidance naming that layer, with no completeness of its
/// own (`answer_stale_layer`; rule 11). Every answer has status 0; any other store error, or a failed
/// search, is `Err`. A `--file` that matches none of the types' files adds a note: the
/// outside-folder one when the file lies outside a partial folder, else the no-match one.
pub fn answer_implementations(
    project: &dyn ProjectHandle,
    root: &Path,
    options: &NavArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> Result<i32, String> {
    let symbol = options.positionals[0].as_str();
    let json = options.options.contains_key("--json");
    let file = options.options.get("--file").map(String::as_str);
    let depth = implementations_depth(options.options.get("--depth").map(String::as_str));
    let read = project.read_state(|p| read_implementations(p, root, symbol, file, depth).map_err(Into::into));
    let read = match read {
        Ok(read) => read,
        Err(error) => return answer_stale_layer(project, false, json, &error, out).map(|()| 0),
    };
    let (found, states) = match read {
        StateRead::Read { value, states } => (value, states),
        StateRead::Unsettled { states } => return unsettled_answer(&states, json, out),
    };
    let used = match &found {
        Found::Types { used, .. } => used.as_slice(),
        Found::Nothing(_) | Found::NotAType(_) => &[],
    };
    let stale = stale_files(project, used);
    let members = state_members(state_completeness(&states).as_ref(), &states, &stale);
    let (filtered_out, collected) = match found {
        Found::Nothing(names) => {
            let names = names?;
            let line = |g: &Glyphs| Ok(not_found_line(symbol, &names, g));
            return guidance_answer(line, glyphs, members, json, out);
        }
        Found::NotAType(node) => {
            let what = describe_symbol_node(&node);
            let words =
                format!("\"{symbol}\" is {what} — not a type something can implement or extend.");
            let line = |g: &Glyphs| Ok(format!("{} {words}", info(g)));
            return guidance_answer(line, glyphs, members, json, out);
        }
        Found::Types { filtered_out, collected, .. } => (filtered_out, collected),
    };
    let answer = ImplementationsAnswer {
        symbol,
        depth,
        file,
        filtered_out,
        // Asked only on a miss, because `is_outside_folder` may run git.
        note: file
            .filter(|_| filtered_out)
            .map(|file| file_miss_note_text(symbol, file, is_outside_folder(project.vcs().as_ref(), project.sources(), root, file))),
        collected,
    };
    let written = if json {
        let mut value = implementations_json(&answer);
        if let Value::Object(object) = &mut value {
            object.extend(members);
        }
        let text = serde_json::to_string_pretty(&value).map_err(|error| error.to_string())?;
        writeln!(out, "{text}")
    } else {
        let mut body = Vec::new();
        print_implementations_text(&answer, glyphs, &mut body).map_err(|error| error.to_string())?;
        let end = state_member_lines(&Value::Object(members));
        write_answer_end(&String::from_utf8_lossy(&body), &end, out)
    };
    written.map(|()| 0).map_err(|error| error.to_string())
}

mod read;
use read::{read_implementations};

/// The info glyph, painted blue in `glyphs`' colours.
fn info(glyphs: &Glyphs) -> String {
    glyphs.colors.paint(glyphs.colors.blue, glyphs.info)
}
