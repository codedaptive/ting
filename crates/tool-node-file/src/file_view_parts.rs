//! `file_view_parts`: the parts of a `node` file answer, read in one state.

use ::server_core::projects::ProjectHandle;
use ::shared::{Node, PROGRAM_NAME};
use ::graph::disk::path_within_root;
use ::graph::graph::reader::GraphReader;
use ::tool_support::completeness::used_records;
use ::tool_support::file_symbol_nodes;
use ::tool_support::folder::{is_outside_folder, outside_folder_text};
use ::tool_support::handlers::node::is_config_language::is_config_language;
use ::tool_support::handlers::tool_failure;
use ::tool_support::handlers::OneStateAnswer;
use ::tool_support::project::IndexedProject;

use super::dependents_summary::dependents_summary;
use super::file_lookup::FileLookup;
use super::file_symbol_map::file_symbol_map;
use super::is_file_stale_on_disk::is_file_stale_on_disk;
use super::numbered_file_text::numbered_file_text;
use super::resolve_indexed_file::{line_suffix, resolve_indexed_file};
use super::test_file_label::test_file_label;

/// The fork's `handleFileView`, as `handle_file_view` runs it inside one state of the index: `file_arg` resolved
/// to one indexed file (`resolve_indexed_file`); none or several are `unmatched`'s answer. The file's symbols (no
/// file, import or export nodes) and dependents (`dependents_summary`) come from the state. `symbols_only` gives the
/// symbol map; a configuration file its keys only (fork #383); a file that still differs on disk from its index
/// record or is gone from disk (`is_file_stale_on_disk`) its symbol map with a notice that its source is left out (SPEC-codegraph-server
/// rule 55's fallback, used when the answer-level catch-up in `node_answer` did not bring the file level); a file that cannot be read its symbol map; otherwise the bytes on disk, numbered like Read
/// (`numbered_file_text`) from `offset`, else from a line suffix on the argument, for `limit` lines, else the
/// suffix's range. A found file is the answer's used file (`used_records`). The symbol map is the answer's `body`,
/// which may be cut; its closing note is the `tail`. The numbered source is bounded by its own budget, so it is the
/// `tail`, kept whole. A store read that failed is `Failed` (`tool_failure`). Every header carries
/// `test_file_label` after the path.
pub fn file_view_parts(
    project: &IndexedProject,
    file_arg: &str,
    offset: Option<f64>,
    limit: Option<usize>,
    symbols_only: bool,
) -> OneStateAnswer {
    let files = match project.graph().store().all_files() {
        Ok(files) => files,
        Err(err) => return OneStateAnswer::Failed(tool_failure(&err.to_string())),
    };
    let lookup = resolve_indexed_file(&files, file_arg);
    let Some(record) = &lookup.file else {
        let (body, tail) = unmatched(project, files.is_empty(), &lookup, file_arg);
        return OneStateAnswer::Answer { body, tail, completeness: None, used: Vec::new() };
    };
    let (offset, limit) = (offset.or(lookup.start), limit.or(lookup.count));
    let path = record.path.as_str();
    let label = test_file_label(path);
    let nodes = file_symbol_nodes(project.graph(), path);
    let deps = dependents_summary(&project.graph().dependent_file_paths(path));
    if let Some(err) = project.graph().take_error() {
        return OneStateAnswer::Failed(tool_failure(&err.to_string()));
    }
    let used = used_records(project, [path]);
    let count = nodes.len();
    let plural = if count == 1 { "" } else { "s" };
    let (head, heading, footer) = if symbols_only {
        (
            format!("**{path}**{label} — {count} symbol{plural}, {deps}"),
            "**Symbols**",
            "> Drop `symbolsOnly` (or pass `offset`/`limit`) to read the source, like Read.".to_string(),
        )
    } else if is_config_language(record.language) {
        (
            format!("**{path}**{label} — configuration/data file, {deps}"),
            "**Keys (values withheld for safety)**",
            "> Values may be secrets, so Ting indexes keys only. Read the file directly if you need a value.".to_string(),
        )
    } else if is_file_stale_on_disk(project, path) {
        (
            format!("**{path}**{label} — changed on disk since this index. {deps}"),
            "**Symbols**",
            format!("> ⚠ `{path}` changed on disk since this index, so its source is left out and the file is listed as stale at the end. Read `{path}` directly for its current content."),
        )
    } else {
        let content = path_within_root(project.root(), path)
            .and_then(|abs| std::fs::read(abs).ok())
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
        if let Some(content) = content {
            let tail = numbered_file_text(path, &content, count, &deps, offset, limit);
            return OneStateAnswer::Answer { body: String::new(), tail, completeness: None, used };
        }
        (
            format!("**{path}**{label} — could not read from disk (it may have moved since indexing). {deps}"),
            "**Symbols**",
            format!("> Read `{path}` directly for its current content."),
        )
    };
    let body = symbol_map_body(head, heading, &nodes, symbols_only);
    OneStateAnswer::Answer { body, tail: format!("\n\n{footer}"), completeness: None, used }
}

/// The header and the symbol map under `heading`; with no symbols, nothing under the header, except in the
/// `symbols_only` answer, which says the file has no indexed symbols.
fn symbol_map_body(head: String, heading: &str, nodes: &[Node], symbols_only: bool) -> String {
    let mut out = vec![head, String::new()];
    if !nodes.is_empty() {
        out.extend(file_symbol_map(heading, nodes));
    } else if symbols_only {
        out.push("_No indexed symbols in this file._".to_string());
    }
    out.join("\n")
}

/// The answer (body, tail) when `file_arg` names no one indexed file: with no `files` indexed, to run
/// `<PROGRAM_NAME> index` (the fork names `codegraph`); with several candidates, up to 25 of them as the body;
/// otherwise, when the argument less its line suffix lies outside a partial folder (`is_outside_folder`),
/// `outside_folder_text`, else the fork's no-match sentence.
fn unmatched(project: &IndexedProject, no_files: bool, lookup: &FileLookup, file_arg: &str) -> (String, String) {
    if no_files {
        return (String::new(), format!("No files indexed. Run `{PROGRAM_NAME} index` first."));
    }
    if lookup.candidates.len() > 1 {
        let mut lines = vec![
            format!("\"{}\" matches {} indexed files — pass a longer path:", lookup.shown, lookup.candidates.len()),
            String::new(),
        ];
        lines.extend(lookup.candidates.iter().take(25).map(|f| format!("- {}", f.path)));
        return (lines.join("\n"), String::new());
    }
    let path = line_suffix(file_arg)
        .and_then(|(suffix, _, _)| file_arg.get(..file_arg.len() - suffix))
        .unwrap_or(file_arg);
    if is_outside_folder(project.root(), path) {
        return (String::new(), outside_folder_text(path));
    }
    (
        String::new(),
        format!("No indexed file matches \"{file_arg}\". Ting indexes source files; configs/docs it doesn't parse won't appear — Read those directly."),
    )
}
