// codechi:test zut
use super::symbol_answer::SymbolAnswer;

#[test]
fn zut_symbol_answer_to_json() {
    let fresh = SymbolAnswer {
        id: "a.rs::Widget::work".into(),
        name: "work".into(),
        kind: "method".into(),
        file: "a.rs".into(),
        start_line: Some(3),
        end_line: Some(5),
        start_byte: Some(20),
        end_byte: Some(48),
        hash: "abc123".into(),
        stale: false,
        source: Some("fn work() {}".into()),
    };
    let stale = SymbolAnswer {
        start_line: None,
        end_line: None,
        start_byte: None,
        end_byte: None,
        hash: "def456".into(),
        stale: true,
        source: None,
        ..fresh.clone()
    };
    let cases: &[(&str, &SymbolAnswer, &str)] = &[
        (
            "fresh",
            &fresh,
            r#"{"id":"a.rs::Widget::work","name":"work","kind":"method","file":"a.rs","start_line":3,"end_line":5,"start_byte":20,"end_byte":48,"hash":"abc123","source":"fn work() {}"}"#,
        ),
        (
            "stale",
            &stale,
            r#"{"id":"a.rs::Widget::work","name":"work","kind":"method","file":"a.rs","hash":"def456","stale":true}"#,
        ),
    ];
    for &(name, answer, expected) in cases {
        assert_eq!(
            serde_json::to_string(&answer.to_json()).unwrap(),
            expected,
            "{name}"
        );
    }
}
