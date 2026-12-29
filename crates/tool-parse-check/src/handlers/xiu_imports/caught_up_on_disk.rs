use super::answer_imports::{miss, on_disk, OnDisk};
use super::indexed_language::indexed_language;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::ToolResult;
use ::shared::Language;
use ::tool_support::checkpoint::BudgetedSync;
use ::tool_support::folder::SparseTop;
use ::tool_support::handlers::xiu::{catch_up, stale_unless_left_out};
use ::tool_support::project::IndexedProject;

pub(super) fn caught_up_on_disk(
    project: &IndexedProject,
    top: &SparseTop,
    file: &str,
    rel: &str,
    fresh_sync: Option<BudgetedSync<'_>>,
) -> Result<OnDisk, ToolResult> {
    let root = project.root();
    let files = project.file_source();
    let on_file = on_disk(files, root, file).ok_or_else(|| miss(project, top, file, rel, fresh_sync))?;
    let (Some(fresh_sync), Some((record, Language::Rust | Language::Python))) =
        (fresh_sync, indexed_language(project, top, &on_file))
    else {
        return Ok(on_file);
    };
    if !stale_unless_left_out(project, top, &on_file.1, record.as_ref(), &on_file.0) {
        return Ok(on_file);
    }
    catch_up(project, fresh_sync);
    on_disk(files, root, file).ok_or_else(|| miss(project, top, file, &on_file.1, None))
}
