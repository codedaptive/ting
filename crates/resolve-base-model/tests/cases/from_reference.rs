//! `UnresolvedRef::from_reference` fills a missing file and language from the from-node.

use resolve_base_model::types::UnresolvedRef;
use resolve_base_model::context::MemoryContext;
use resolve_base_model::test_support::node;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::NodeKind;
use ::shared_model::UnresolvedReference;

fn reference(file_path: Option<&str>, language: Option<Language>) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: "caller".into(),
        reference_name: "foo".into(),
        reference_kind: EdgeKind::Calls.into(),
        line: 4,
        column: 2,
        file_path: file_path.map(String::from),
        language,
        candidates: None,
        row_id: Some(9),
    }
}

fn context() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node(
        "caller",
        NodeKind::Function,
        "run",
        "src/a.py::run",
        "src/a.py",
        Language::Python,
        1,
    ));
    ctx
}

#[test]
fn denormalized_fields_are_used_when_present() {
    let r = UnresolvedRef::from_reference(
        &reference(Some("x.ts"), Some(Language::Typescript)),
        &context(),
    );
    assert_eq!(
        (r.file_path.as_str(), r.language),
        ("x.ts", Language::Typescript)
    );
    assert_eq!((r.line, r.column, r.row_id), (4, 2, Some(9)));
}

#[test]
fn missing_or_empty_fields_come_from_the_from_node() {
    let r = UnresolvedRef::from_reference(&reference(Some(""), None), &context());
    assert_eq!(
        (r.file_path.as_str(), r.language),
        ("src/a.py", Language::Python)
    );
}

#[test]
fn an_unknown_from_node_gives_empty_and_unknown() {
    let r = UnresolvedRef::from_reference(&reference(None, None), &MemoryContext::default());
    assert_eq!((r.file_path.as_str(), r.language), ("", Language::Unknown));
}
