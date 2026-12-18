// codechi:test rit
use super::recorded_bundle::recorded_bundle;
use super::FileOutcome;
use ::extract::extract_file;
use ::source_files::SourceStat;
use ::shared::{Language, ReferenceKind, UnresolvedReference};

#[test]
fn stamps_nodes_and_fills_only_missing_reference_fields() {
    let text = "fn a() {} fn b() {}";
    let mut result = extract_file("a.rs", text, Language::Rust).unwrap();
    assert!(!result.nodes.is_empty());
    let reference = UnresolvedReference {
        from_node_id: "a".into(),
        reference_name: "b".into(),
        reference_kind: ReferenceKind::FunctionRef,
        line: 1,
        column: 0,
        file_path: None,
        language: None,
        candidates: None,
        row_id: None,
        ..Default::default()
    };
    let mut own = reference.clone();
    own.file_path = Some("other.ts".into());
    own.language = Some(Language::Typescript);
    result.unresolved_references = vec![reference, own];
    let bundle = recorded_bundle(
        "a.rs",
        text,
        Language::Rust,
        &SourceStat {
            size: 19,
            modified_at: 1,
        },
        FileOutcome::Indexed,
        result,
        42,
    );
    assert!(bundle.record.is_some());
    assert!(bundle.nodes.iter().all(|node| node.updated_at == 42));
    assert_eq!(
        (
            bundle.references[0].file_path.as_deref(),
            bundle.references[0].language
        ),
        (Some("a.rs"), Some(Language::Rust))
    );
    assert_eq!(
        (
            bundle.references[1].file_path.as_deref(),
            bundle.references[1].language
        ),
        (Some("other.ts"), Some(Language::Typescript))
    );
}
