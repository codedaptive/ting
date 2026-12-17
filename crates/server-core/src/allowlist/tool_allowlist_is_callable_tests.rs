// codechi:test zit
use super::ToolAllowlist;

#[test]
fn without_an_allowlist_every_tool_may_be_called() {
    let none = ToolAllowlist::untold(None);
    assert!(none.is_callable("explore"));
    assert!(none.is_callable("node"));
    assert!(none.is_callable("anything"));
}

#[test]
fn an_allowlist_lets_only_its_names_through() {
    let list = ToolAllowlist::untold(Some("node"));
    assert!(list.is_callable("node"));
    assert!(!list.is_callable("explore"));
    assert!(!list.is_callable("codegraph_node"));
    let old = ToolAllowlist::untold(Some("codegraph_node"));
    assert!(!old.is_callable("node"));
}
