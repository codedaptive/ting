// codechi:test zit
use super::ToolAllowlist;

#[test]
fn without_an_allowlist_only_the_default_surface_is_listed() {
    let none = ToolAllowlist::untold(None);
    assert!(none.is_listed("explore"));
    assert!(!none.is_listed("node"));
    assert!(!none.is_listed("explore_more"));
    assert!(!none.is_listed("codegraph_explore"));
    assert!(ToolAllowlist::told("").is_listed("explore"));
}

#[test]
fn an_allowlist_replaces_the_default_surface() {
    let list = ToolAllowlist::told("node,impact,my_tool,team_search");
    assert!(!list.is_listed("explore"));
    assert!(list.is_listed("node"));
    assert!(list.is_listed("impact"));
    assert!(list.is_listed("my_tool"));
    assert!(!list.is_listed("search"));
}
