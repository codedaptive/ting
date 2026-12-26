//! `files_parts`: the parts of a `files` answer, read in one state of the index.
//! No sibling test: it reads a real store. `files` of `zit_index_state_all_answers_end_with_index_lines`
//! (crates/tessera/tests/tools/tool_index_state_all.rs) and crates/tessera/tests/tools/tool_nav_handle_files.rs
//! prove it.

use ::shared::FileRecord;
use ::shared::PROGRAM_NAME;
use ::tool_support::folder::{is_outside_index, outside_folder_text};
use ::tool_support::handlers::{tool_failure, OneStateAnswer};
use ::tool_support::project::IndexedProject;

use super::files_args::FilesArgs;
use super::files_format::FilesFormat;
use super::format_files_flat::format_files_flat;
use super::format_files_grouped::format_files_grouped;
use super::format_files_tree::format_files_tree;
use super::glob_matches::glob_matches;
use super::normalize_path_filter::normalize_path_filter;

pub(crate) fn files_parts(project: &IndexedProject, args: &FilesArgs) -> OneStateAnswer {
    let all = match project.graph().store().all_files() {
        Ok(all) => all,
        Err(err) => return OneStateAnswer::Failed(tool_failure(&err.to_string())),
    };
    let answer = |body: String, tail: String| OneStateAnswer::Answer { body, tail, completeness: None, used: Vec::new() };
    if all.is_empty() {
        return answer(String::new(), format!("No files indexed. Run `{PROGRAM_NAME} index` first."));
    }
    let filter = args.path.as_deref().map(normalize_path_filter).unwrap_or_default();
    let under = |f: &FileRecord| {
        filter.is_empty()
            || f.path == filter
            || f.path.strip_prefix(filter.as_str()).is_some_and(|rest| rest.starts_with('/'))
    };
    let files: Vec<&FileRecord> = all
        .iter()
        .filter(|f| under(f))
        .filter(|f| args.pattern.as_deref().is_none_or(|p| glob_matches(p, &f.path)))
        .collect();
    if files.is_empty() {
        let tail = match args.path.as_deref() {
            Some(path) if is_outside_index(project, path) => outside_folder_text(path),
            _ => "No files found matching the criteria.".to_string(),
        };
        return answer(String::new(), tail);
    }
    let body = match args.format {
        FilesFormat::Flat => format_files_flat(&files, args.include_metadata),
        FilesFormat::Grouped => format_files_grouped(&files, args.include_metadata),
        FilesFormat::Tree => format_files_tree(&files, args.include_metadata, args.max_depth),
    };
    answer(body, String::new())
}
