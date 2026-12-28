use super::name_unread_lineage::name_unread_lineage;
use ::server_core::protocol::ToolResult;
use ::tool_support::project::StatusLineage;

pub(super) fn naming_unread(
    lineage: Option<StatusLineage>,
    answer: impl FnOnce(Option<StatusLineage>) -> ToolResult,
) -> ToolResult {
    let unread = lineage.is_none();
    let result = answer(lineage);
    if unread { name_unread_lineage(result) } else { result }
}
