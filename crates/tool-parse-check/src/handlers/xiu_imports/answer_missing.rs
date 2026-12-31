use super::imports_json;
use crate::handlers::xiu_module_path::{in_one_state, unsupported};
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::ToolResult;
use ::shared::Language;
use ::source_files::detect_language_with;
use ::tool_support::checkpoint::BudgetedSync;
use ::tool_support::completeness::{stale_records_with, used_records, Completeness};
use ::tool_support::folder::SparseTop;
use ::tool_support::handlers::xiu::{catch_up, indexes_path, stale_unless_left_out, NOT_INDEXED};
use ::tool_support::handlers::{answer_json_in_one_state, OneStateAnswer};
use ::tool_support::project::IndexedProject;

pub(super) fn answer_missing(
    project: &IndexedProject,
    top: &SparseTop,
    rel: &str,
    fresh_sync: Option<BudgetedSync<'_>>,
) -> ToolResult {
    let root = project.root();
    let files = project.file_source();
    let record = project.graph().store().file_by_path(rel).ok().flatten();
    let held = record.is_some();
    if !held && !indexes_path(files, root, top, rel) {
        return in_one_state(
            project,
            imports_json(rel, None, false, Some(NOT_INDEXED), &[]),
        );
    }
    let language = detect_language_with(files, rel, None, None, Some(root));
    if !matches!(language, Language::Rust | Language::Python) {
        return unsupported(project, language.as_str());
    }
    if let Some(fresh_sync) = fresh_sync.filter(|_| {
        held && stale_unless_left_out(project, top, rel, record.as_ref(), &root.join(rel))
    }) {
        catch_up(project, fresh_sync);
    }
    answer_json_in_one_state(project, |project| {
        let used = used_records(project, [rel]);
        let stale = !stale_records_with(project.file_source(), project.root(), top, &used).is_empty();
        OneStateAnswer::Answer {
            body: serde_json::to_string_pretty(&imports_json(rel, None, stale, None, &[]))
                .unwrap_or_default(),
            tail: String::new(),
            completeness: stale.then(Completeness::default),
            used,
        }
    })
}
