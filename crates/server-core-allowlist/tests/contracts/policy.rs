use tool_protocol::ToolListing;
use server_core_allowlist::allowlist::ToolAllowlist;

#[test]
fn a_blank_client_list_shows_explore_but_allows_other_calls() {
    let tools = ToolAllowlist::told(" ,  , ");
    assert!(tools.is_listed("explore"));
    assert!(!tools.is_listed("node"));
    assert!(tools.is_callable("node"));
}

#[test]
fn a_session_list_replaces_the_default_and_refuses_cached_tools() {
    let tools = ToolAllowlist::told(" node, ,grep, node ");
    for (name, allowed) in [("node", true), ("grep", true), ("explore", false), ("Node", false)] {
        assert_eq!(tools.is_listed(name), allowed);
        assert_eq!(tools.is_callable(name), allowed);
    }
    assert!(tools.refusal("explore").contains("this session"));
}

#[test]
fn a_client_without_a_setting_inherits_the_process_list() {
    let tools = ToolAllowlist::untold(Some("node"));
    assert!(tools.is_listed("node"));
    assert!(!tools.is_callable("explore"));
    assert!(tools.refusal("explore").contains("disabled via CCTING_MCP_TOOLS"));
}
