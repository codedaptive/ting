// codechi:test zit
use super::ToolAllowlist;

#[test]
fn an_untold_session_names_the_process_variable() {
    let u = ToolAllowlist::untold(Some("node"));
    assert_eq!(
        u.refusal("explore"),
        "Error: Tool explore is disabled via CCTING_MCP_TOOLS"
    );
}

#[test]
fn a_told_session_names_its_own_list() {
    let t = ToolAllowlist::told("node");
    assert_eq!(
        t.refusal("explore"),
        "Error: Tool explore is not enabled for this session (CCTING_MCP_TOOLS)"
    );
}
