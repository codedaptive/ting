// codechi:test rit
use super::{symbol_answer_of, SymbolAnswer};
use ::shared::{Language, Node, NodeKind};

/// `Widget::work` on line 3 of `struct Widget;\nimpl Widget {\n    fn work(&self) {}\n}\n`, columns 4 to 21.
fn work_node() -> Node {
    Node {
        id: "work-id".into(),
        kind: NodeKind::Method,
        name: "work".into(),
        qualified_name: "Widget::work".into(),
        file_path: "src/a.rs".into(),
        language: Language::Rust,
        start_line: 3,
        end_line: 3,
        start_column: 4,
        end_column: 21,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    }
}

#[test]
fn zut_symbol_answer_of() {
    let bytes: &[u8] = b"struct Widget;\nimpl Widget {\n    fn work(&self) {}\n}\n";
    let answer =
        |start_line, end_line, start_byte, end_byte, stale, source: Option<&str>| SymbolAnswer {
            id: "src/a.rs::Widget::work".into(),
            name: "work".into(),
            kind: "method".into(),
            file: "src/a.rs".into(),
            start_line,
            end_line,
            start_byte,
            end_byte,
            hash: "abc123".into(),
            stale,
            source: source.map(Into::into),
        };
    for (name, disk, with_source, expected) in [
        (
            "fresh with source",
            Some(bytes),
            true,
            answer(
                Some(3),
                Some(3),
                Some(33),
                Some(50),
                false,
                Some("fn work(&self) {}"),
            ),
        ),
        (
            "fresh without source",
            Some(bytes),
            false,
            answer(Some(3), Some(3), Some(33), Some(50), false, None),
        ),
        (
            "stale",
            None,
            true,
            answer(None, None, None, None, true, None),
        ),
    ] {
        assert_eq!(
            symbol_answer_of(&work_node(), disk, "abc123", with_source),
            expected,
            "{name}"
        );
    }
}
