use ::server_core::protocol::ToolResult;
use ::tool_support::completeness::index_block_start;

pub(super) fn name_unread_lineage(mut result: ToolResult) -> ToolResult {
    if result.is_error {
        return result;
    }
    if let [item] = result.content.as_mut_slice() {
        match index_block_start(&item.text) {
            Some(start) => item.text.insert_str(start, "Not read in time: lineage\n\n"),
            None => item.text.push_str("\n\nNot read in time: lineage"),
        }
    }
    result
}
