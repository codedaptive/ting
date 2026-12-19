use super::tool_call_asks::tool_call_asks;

#[test]
fn zut_only_status_observes_without_asking() {
    for (name, expected) in [("status", false), ("explore", true), ("search", true), ("callers", true)] {
        assert_eq!(tool_call_asks(name), expected, "{name}");
    }
}
