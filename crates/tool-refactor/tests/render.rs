use serde_json::json;
use tool_refactor::render::render;

#[test]
fn evidence_is_text() {
    let text = render(
        json!({"candidates":[{"kind":"around","weight":2,"unit":"a","items":["c::work"],
        "evidence":{"uses":[{"item":"c::work","file":"a/lib.rs","line":9,"column":7}],
        "wrappers":[{"item":"b::run","file":"b/lib.rs","line":3}]},"fix":"Use b's item."}],
        "completeness":{"reasons":[{"detail":"Showing 50 of 60"}]}}),
    );
    for s in [
        "Uses c::work at a/lib.rs:9:7",
        "Wrapped by b::run at b/lib.rs:3",
        "Use b's item.",
        "Showing 50 of 60",
    ] {
        assert!(text.contains(s), "{text}");
    }
    assert!(!text.contains('{'));
    let copy = render(json!({"candidates":[{"kind":"duplicate",
        "evidence":{"class":"test-setup","tokens":25}}]}));
    assert!(copy.contains("test-setup duplicate, 25 tokens"));
    assert_eq!(render(json!({"unsupported":"unsupported"})), "unsupported");
    assert!(render(json!({"candidates":[]})).contains("No refactor candidates"));
}
