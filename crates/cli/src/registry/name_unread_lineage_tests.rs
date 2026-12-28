use super::name_unread_lineage::name_unread_lineage;
use ::server_core::protocol::ToolResult;

#[test]
fn zut_name_unread_lineage() {
    for (is_error, text, expected) in [
        (false, "**Languages:**\n- rust: 1\n\nIndex: abc write 4", "**Languages:**\n- rust: 1\n\nNot read in time: lineage\n\nIndex: abc write 4"),
        (false, "body\n\nIndex: a write 1\nIndex: b write 2", "body\n\nNot read in time: lineage\n\nIndex: a write 1\nIndex: b write 2"),
        (false, "body", "body\n\nNot read in time: lineage"),
        (true, "the store could not be read", "the store could not be read"),
    ] {
        let result = name_unread_lineage(ToolResult { is_error, ..ToolResult::text(text) });
        assert_eq!(result, ToolResult { is_error, ..ToolResult::text(expected) }, "{text}");
    }
}
