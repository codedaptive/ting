use tool_orphans_fake::{FakeIo, FakeStore};
use project_fake::FakeProject;

#[test]
fn missing_symbol_has_no_index_footer() {
    let project = FakeProject::new("/fixture");
    let answer = tool_orphans_references::answer_references(&project, &Default::default(), None, &FakeStore::default(), &FakeIo::default());
    let text = &answer.content[0].text;
    assert!(text.contains("symbol"), "{text}");
    assert!(!text.contains("Index:"));
}

#[test]
fn references_refuses_invalid_inputs_before_reading_the_index() {
    use serde_json::json;
    use tool_orphans_references::answer_references;
    let project = FakeProject::new("/fixture");
    for input in [json!(""), json!(3), json!(null)] {
        let args = json!({"symbol": input, "format": "text"});
        assert!(answer_references(&project, args.as_object().unwrap(), None, &FakeStore::default(), &FakeIo::default()).is_error);
    }
    for (format, expected) in [(json!("text"), "✗ format must be json, got \"text\""), (json!(1), "✗ format must be json.")] {
        let args = json!({"symbol": "absent", "format": format});
        let answer = answer_references(&project, args.as_object().unwrap(), None, &FakeStore::default(), &FakeIo::default());
        assert!(!answer.is_error);
        assert_eq!(answer.content[0].text, expected);
    }
}
