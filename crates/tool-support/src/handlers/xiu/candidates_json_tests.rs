// codechi:test zit
use super::candidates_json::candidates_json;
use super::symbol_answer::SymbolAnswer;

#[test]
fn zut_candidates_json() {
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
    let cases: &[(&str, &[SymbolAnswer], &str)] = &[
        (
            "two candidates, source dropped",
            &two,
            r#"{"candidates":[{"id":"a.rs::Verdict","name":"Verdict","kind":"enum","file":"a.rs","start_line":1,"end_line":4,"start_byte":0,"end_byte":30,"hash":"abc123"},{"id":"b.rs::Verdict","name":"Verdict","kind":"enum","file":"b.rs","start_line":1,"end_line":4,"hash":"def456","stale":true}]}"#,
        ),
        ("no candidates", &[], r#"{"candidates":[]}"#),
    ];
    for &(name, candidates, expected) in cases {
        assert_eq!(
            serde_json::to_string(&candidates_json(candidates)).unwrap(),
            expected,
            "{name}"
        );
    }
}
