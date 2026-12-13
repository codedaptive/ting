use tool_support_xiu::{candidates_json, not_found, SymbolAnswer};
#[test]
fn ambiguity_preserves_order_and_staleness_but_never_returns_source() {
    let first = SymbolAnswer {
        id: "a.rs::Verdict".into(),
        name: "Verdict".into(),
        kind: "enum".into(),
        file: "a.rs".into(),
        start_line: Some(1),
        end_line: Some(4),
        start_byte: Some(0),
        end_byte: Some(30),
        hash: "abc123".into(),
        stale: false,
        source: Some("enum Verdict {}".into()),
    };
    let second = SymbolAnswer {
        id: "b.rs::Verdict".into(),
        file: "b.rs".into(),
        start_byte: None,
        end_byte: None,
        hash: "def456".into(),
        stale: true,
        source: None,
        ..first.clone()
    };
    let two = [first, second];

    let result = candidates_json(&two);
    let values = result["candidates"].as_array().unwrap();
    assert_eq!(values.len(), 2);
    for (value, symbol) in values.iter().zip(&two) {
        assert_eq!(value["id"], symbol.id);
        assert!(value.get("source").is_none());
    }
    assert_eq!(values[1]["stale"], true);
}

#[test]
fn a_miss_keeps_only_the_spelling_hint_from_the_lookup_note() {
    for suffix in ["", "Did you mean: alpha, beta"] {
        let result = not_found("alph", &format!("Results aggregated. {suffix}"));
        assert!(result["candidates"].as_array().unwrap().is_empty());
        let text = result["not_found"].as_str().unwrap();
        assert!(text.contains("alph") && !text.contains("aggregated") && text.ends_with(suffix));
    }
}
