use tool_orphans_fake::{FakeIo, FakeStore};
use project_fake::FakeProject;

#[test]
fn missing_symbol_has_no_index_footer() {
    let project = FakeProject::new("/fixture");
    let answer = tool_orphans_reachable::answer_reachable(&project, &Default::default(), None, &FakeStore::default(), &FakeIo::default());
    let text = &answer.content[0].text;
    assert!(text.contains("symbol"), "{text}");
    assert!(!text.contains("Index:"));
}

#[test]
fn reachable_reports_a_lookup_miss_with_its_index_state() {
    use serde_json::{json, Value};
    use tool_orphans_reachable::answer_reachable;
    let project = FakeProject::new("/fixture");
    for args in [json!({"symbol": "gone"}), json!({"symbol": "gone", "format": "json"})] {
        let answer = answer_reachable(&project, args.as_object().unwrap(), None, &FakeStore::default(), &FakeIo::default());
        let body: Value = serde_json::from_str(&answer.content[0].text).unwrap();
        assert_eq!(body["not_found"], "No symbol named \"gone\" in the index.");
        assert_eq!(body["candidates"], json!([]));
        assert!(body.get("indexState").is_some());
        assert!(body.get("by").is_none());
    }
}
