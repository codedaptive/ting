use server_core_allowlist::allowlist::ToolAllowlist;
use tool_protocol::contracts;

#[test]
fn session_policy() {
    for (policy, names) in [
        (ToolAllowlist::untold(None), vec!["explore"]),
        (ToolAllowlist::told("  node, grep, node "), vec!["node", "grep"]),
    ] {
        contracts::tool_listing(&policy, &names);
        for name in ["", "node", "Node", "grep", "explore"] {
            assert_eq!(
                policy.is_callable(name),
                policy.names.is_none() || names.contains(&name)
            );
        }
    }
}
