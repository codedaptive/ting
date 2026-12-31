use super::name_unread_lineage::name_unread_lineage;
use ::server_core::protocol::ToolResult;
use ::tool_status::handlers::status::StatusLineage;

pub(super) fn naming_unread(
    lineage: Option<StatusLineage>,
    answer: impl FnOnce(StatusLineage) -> ToolResult,
) -> ToolResult {
    match lineage {
        Some(lineage) => answer(lineage),
        None => name_unread_lineage(answer(StatusLineage::Read(Vec::new()))),
    }
}
