use ::server_core::projects::ProjectHandle;
use ::shared::{Node, PROGRAM_NAME};
use ::graph::disk::path_within_root_in;
use ::graph::graph::reader::GraphReader;
use ::tool_support::completeness::used_records;
use ::tool_support::file_symbol_nodes;
use ::shared::git::default_vcs;
use ::tool_support::folder::{is_outside_index, outside_folder_text, sparse_top_of};
use ::tool_support::handlers::node::is_config_language::is_config_language;
use ::tool_support::handlers::tool_failure;
use ::tool_support::handlers::xiu::{path_read, PathRead, Unread};
use ::tool_support::handlers::OneStateAnswer;
use ::tool_support::project::IndexedProject;

use super::dependents_summary::dependents_summary;
use super::file_lookup::FileLookup;
use super::file_symbol_map::file_symbol_map;
use super::is_file_stale_on_disk::is_file_stale_on_disk;
use super::numbered_file_text::numbered_file_text;
use super::resolve_indexed_file::{line_suffix, resolve_indexed_file};
use super::test_file_label::test_file_label;

pub(crate) fn file_view_parts(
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
    let top = sparse_top_of(&default_vcs(), project.root());
    let view = match path_read(project, &top, &record.path) {
        PathRead::Unread(kind) => return unread_answer(&record.path, &kind),
        PathRead::View(bytes) => Some(bytes),
        PathRead::Folder => None,
    };
    let from_view = view.is_some();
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
    } else if !from_view && is_file_stale_on_disk(project, &top, path) {
        (
            format!("**{path}**{label} — changed on disk since this index. {deps}"),
            "**Symbols**",
            format!("> ⚠ `{path}` changed on disk since this index, so its source is left out and the file is listed as stale at the end. Read `{path}` directly for its current content."),
        )
    } else {
        if let Some(bytes) = view.unwrap_or_else(|| folder_bytes(project, path)) {
            let content = String::from_utf8_lossy(&bytes);
            let tail = numbered_file_text(path, &content, count, &deps, offset, limit);
            return OneStateAnswer::Answer { body: String::new(), tail, completeness: None, used };
        }
        let reason = if from_view {
            "not in the committed view"
        } else {
            "could not read from disk (it may have moved since indexing)"
        };
        (
            format!("**{path}**{label} — {reason}. {deps}"),
            "**Symbols**",
            format!("> Read `{path}` directly for its current content."),
        )
    };
    let body = symbol_map_body(head, heading, &nodes, symbols_only);
    OneStateAnswer::Answer { body, tail: format!("\n\n{footer}"), completeness: None, used }
}

fn unread_answer(path: &str, kind: &Unread) -> OneStateAnswer {
    let tail = match kind {
        Unread::Unknown => format!("{path}: {}.", kind.reason()),
        Unread::LeftOut => outside_folder_text(path),
    };
    OneStateAnswer::Answer {
        body: String::new(),
        tail,
        completeness: None,
        used: Vec::new(),
    }
}

fn folder_bytes(project: &IndexedProject, path: &str) -> Option<Vec<u8>> {
    let files = project.file_source();
    let full = path_within_root_in(files, project.root(), path)?;
    files.read_file(&full, u64::MAX).ok()?.bytes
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
    (String::new(), absent_file_tail(project, path, file_arg))
}

fn absent_file_tail(project: &IndexedProject, path: &str, file_arg: &str) -> String {
    if is_outside_index(project, path) {
        return outside_folder_text(path);
    }
    format!("No indexed file matches \"{file_arg}\". Ting indexes source files; configs/docs it doesn't parse won't appear — Read those directly.")
}
