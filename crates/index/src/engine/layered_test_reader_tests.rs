// codechi:test rit

use super::engine_test_support::node;
use super::layered_test_reader::LayeredTestReader;
use ::shared::{EdgeKind, ReferenceKind, UnresolvedReference};
use ::store::{CountReads, ReferenceReads};

fn reference(id: i64, from: &str, name: &str, kind: EdgeKind) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: from.into(),
        reference_name: name.into(),
        reference_kind: ReferenceKind::Edge(kind),
        line: 1,
        column: 0,
        file_path: None,
        language: None,
        candidates: None,
        row_id: Some(id),
        ..Default::default()
    }
}

#[test]
fn failed_references_from_nodes_filters_sorts_and_deduplicates_ids() {
    let reader = LayeredTestReader {
        failed_references: vec![
            reference(2, "b", "last", EdgeKind::Calls),
            reference(9, "a", "second", EdgeKind::Imports),
            reference(8, "a", "excluded_kind", EdgeKind::References),
            reference(5, "c", "excluded_node", EdgeKind::Calls),
            reference(3, "a", "first", EdgeKind::Calls),
        ],
        ..Default::default()
    };
    let result = reader
        .failed_references_from_nodes(
            &["b", "a", "a"],
            &[
                ReferenceKind::Edge(EdgeKind::Calls),
                ReferenceKind::Edge(EdgeKind::Imports),
            ],
        )
        .unwrap();
    let actual: Vec<_> = result
        .iter()
        .map(|r| (r.from_node_id.as_str(), r.row_id, r.reference_name.as_str()))
        .collect();
    assert_eq!(
        actual,
        vec![
            ("a", Some(3), "first"),
            ("a", Some(9), "second"),
            ("b", Some(2), "last"),
        ]
    );
}

#[test]
fn failed_references_from_nodes_with_no_ids_is_empty() {
    let reader = LayeredTestReader {
        failed_references: vec![reference(1, "a", "target", EdgeKind::Calls)],
        ..Default::default()
    };
    assert!(reader
        .failed_references_from_nodes(&[], &[ReferenceKind::Edge(EdgeKind::Calls)])
        .unwrap()
        .is_empty());
}

#[test]
fn failed_references_from_nodes_with_no_kinds_is_empty() {
    let reader = LayeredTestReader {
        failed_references: vec![reference(1, "a", "target", EdgeKind::Calls)],
        ..Default::default()
    };
    assert!(reader.failed_references_from_nodes(&["a"], &[]).unwrap().is_empty());
}

#[test]
fn parsed_file_counts_with_no_files_is_empty() {
    let reader = LayeredTestReader {
        nodes: vec![node("a", "orphan.rs", "A", 1)],
        ..Default::default()
    };
    assert!(reader.parsed_file_counts().unwrap().is_empty());
}
