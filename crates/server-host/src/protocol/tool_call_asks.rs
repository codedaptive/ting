pub(super) fn tool_call_asks(tool_name: &str) -> bool {
    tool_name != "status"
}
