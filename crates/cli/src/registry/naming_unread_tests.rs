use super::naming_unread::naming_unread;
use ::server_core::protocol::ToolResult;
use ::tool_support::project::StatusLineage;

#[test]
fn zut_naming_unread() {
    for (lineage, is_error, expected) in [
        (None, false, "status\n\nNot read in time: lineage"),
        (Some(StatusLineage::NotRead), false, "status"),
        (Some(StatusLineage::Read(vec![])), false, "status"),
        (None, true, "status"),
    ] {
        let mut received = None;
        let result = naming_unread(lineage.clone(), |value| {
            received = Some(value);
            ToolResult { is_error, ..ToolResult::text("status") }
        });
        assert_eq!(received, Some(lineage), "is_error={is_error}");
        assert_eq!(result, ToolResult { is_error, ..ToolResult::text(expected) }, "{received:?}");
    }
}
