// codechi:test zit
use super::symbol_answer::SymbolAnswer;
use super::symbols_in_answer::SymbolsInAnswer;

#[test]
fn zut_symbols_in_answer_to_json() {
    let widget = SymbolAnswer {
        id: "a.rs::Widget".into(),
        name: "Widget".into(),
        kind: "struct".into(),
        file: "a.rs".into(),
        start_line: Some(1),
        end_line: Some(2),
        start_byte: Some(0),
        end_byte: Some(17),
        hash: "abc123".into(),
        stale: false,
        source: Some("struct Widget {}".into()),
    };
    let work = SymbolAnswer {
        id: "a.rs::Widget::work".into(),
        name: "work".into(),
        kind: "method".into(),
        start_line: Some(4),
        end_line: Some(4),
        start_byte: None,
        end_byte: None,
        ..widget.clone()
    };
    let fresh = SymbolsInAnswer {
        file: "a.rs".into(),
        hash: "abc123".into(),
        stale: false,
        not_indexed: None,
        symbols: vec![widget, work],
    };
    let stale = SymbolsInAnswer {
        file: "new.rs".into(),
        hash: "def456".into(),
        stale: true,
        not_indexed: None,
        symbols: vec![],
    };
    let not_indexed = SymbolsInAnswer {
        file: "notes.txt".into(),
        hash: "789abc".into(),
        stale: false,
        not_indexed: Some("not a source file".into()),
        symbols: vec![],
    };
    let cases: &[(&str, &SymbolsInAnswer, &str)] = &[
        (
            "fresh with two symbols",
            &fresh,
            r#"{"file":"a.rs","hash":"abc123","symbols":[{"id":"a.rs::Widget","name":"Widget","kind":"struct","start_line":1,"end_line":2,"start_byte":0,"end_byte":17},{"id":"a.rs::Widget::work","name":"work","kind":"method","start_line":4,"end_line":4}]}"#,
        ),
        (
            "stale with no symbols",
            &stale,
            r#"{"file":"new.rs","hash":"def456","stale":true,"symbols":[]}"#,
        ),
        (
            "not indexed",
            &not_indexed,
            r#"{"file":"notes.txt","hash":"789abc","not_indexed":"not a source file","symbols":[]}"#,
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
