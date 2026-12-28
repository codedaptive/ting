use super::naming_unread::naming_unread;
use ::server_core::protocol::ToolResult;
use ::tool_status::handlers::status::StatusLineage;

#[test]
fn zut_naming_unread() {
    for (lineage, is_error, expected_lineage, expected) in [
        (None, false, StatusLineage::Read(vec![]), "status\n\nNot read in time: lineage"),
        (Some(StatusLineage::NotRead), false, StatusLineage::NotRead, "status"),
        (Some(StatusLineage::Read(vec![])), false, StatusLineage::Read(vec![]), "status"),
        (None, true, StatusLineage::Read(vec![]), "status"),
    ] {
        let mut received = None;
        let result = naming_unread(lineage.clone(), |value| {
            received = Some(value);
            ToolResult { is_error, ..ToolResult::text("status") }
        });
        assert_eq!(received, Some(expected_lineage), "lineage={lineage:?}, is_error={is_error}");
        assert_eq!(result, ToolResult { is_error, ..ToolResult::text(expected) }, "{received:?}");
    }
}
