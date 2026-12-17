//! `files_parts`: the parts of a `files` answer, read in one state of the index.

use ::tool_protocol::ProjectHandle;
use ::shared_model::FileRecord;
use ::shared::PROGRAM_NAME;
use ::tool_support_folder::{is_outside_folder, outside_folder_text};
use ::tool_support_arguments::tool_failure;
use ::tool_support_answers::OneStateAnswer;

use super::files_args::FilesArgs;
use super::files_format::FilesFormat;
use super::format_files_flat::format_files_flat;
use super::format_files_grouped::format_files_grouped;
use super::format_files_tree::format_files_tree;
use super::glob_matches::glob_matches;
use super::normalize_path_filter::normalize_path_filter;

/// The fork's `handleFiles` answer, as `handle_files` runs it inside one state: every file record of `project` (by
/// path), kept when it is the `path` filter's directory or below it (`normalize_path_filter`) and matches the
/// `pattern` glob (`glob_matches`), laid out in the call's format as the `body`, which may be cut. No file indexed,
/// and no file left after the filters, are the `tail` with an empty body: the fork's own sentences, except that no
/// file left under a `path` filter outside a partial folder (`is_outside_folder`) gives `outside_folder_text` for the
/// path as given. A failed store read is `Failed` (`tool_failure`). The answer has no completeness line of its own, and its used
/// files are none: a listing shows no file's content, so no listed file's staleness changes what it shows.
pub(crate) fn files_parts(project: &dyn ProjectHandle, args: &FilesArgs) -> OneStateAnswer {
    let all = match project.graph().all_files() {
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
            Some(path) if is_outside_folder(project.vcs().as_ref(), project.sources(), project.root(), path) => outside_folder_text(path),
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
