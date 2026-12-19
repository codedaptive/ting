use super::tool_registry;

#[test]
fn zut_only_status_observes_without_asking() {
    let registry = tool_registry();
    for (name, expected) in [
        ("status", false),
        ("explore", true),
        ("search", true),
        ("grep", true),
        ("callers", true),
    ] {
        let tool = registry.get(name).unwrap();
        assert_eq!(tool.asks_for_queued_job(), expected, "{name}");
    }
}
