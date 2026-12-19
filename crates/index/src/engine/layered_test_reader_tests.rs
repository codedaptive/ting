// codechi:test rit
//! Contract tests for the in-memory layered reader's failed references and parsed file counts.

use super::engine_test_support::node;
use super::layered_test_reader::LayeredTestReader;
use ::shared::{EdgeKind, FileRecord, Language, NodeKind, ReferenceKind, UnresolvedReference};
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

fn file(path: &str, language: Language, node_count: u32) -> FileRecord {
    FileRecord {
        path: path.into(),
        content_hash: String::new(),
        language,
        size: 0,
        modified_at: 0,
        indexed_at: 0,
        node_count,
        errors: None,
        test_level: None,
        generated: Some(false),
        reads_env: None,
    }
}

#[test]
fn failed_references_named_filters_sorts_and_pairs_nodes() {
    let reader = LayeredTestReader {
        nodes: vec![node("b", "b.rs", "B", 1), node("a", "a.rs", "A", 1)],
        failed_references: vec![
            reference(5, "a", "pkg::zebra", EdgeKind::Calls),
            reference(7, "b", "pkg::alpha", EdgeKind::Calls),
            reference(3, "a", "src/alpha.ts", EdgeKind::Imports),
            reference(2, "missing", "pkg::alpha", EdgeKind::Calls),
            reference(1, "a", "pkg::other", EdgeKind::Calls),
        ],
        ..Default::default()
    };
    let result = reader.failed_references_named(&["zebra", "alpha"]).unwrap();
    let actual: Vec<_> = result
        .iter()
        .map(|(r, n)| {
            (
                r.row_id,
                r.reference_name.as_str(),
                r.from_node_id.as_str(),
                n.id.as_str(),
                n.name.as_str(),
            )
        })
        .collect();
    assert_eq!(
        actual,
        vec![
            (Some(3), "src/alpha.ts", "a", "a", "A"),
            (Some(7), "pkg::alpha", "b", "b", "B"),
            (Some(5), "pkg::zebra", "a", "a", "A"),
        ]
    );
}

#[test]
fn failed_references_named_with_no_tails_is_empty() {
    let reader = LayeredTestReader {
        nodes: vec![node("a", "a.rs", "A", 1)],
        failed_references: vec![reference(1, "a", "pkg::alpha", EdgeKind::Calls)],
        ..Default::default()
    };
    assert!(reader.failed_references_named(&[]).unwrap().is_empty());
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
fn parsed_file_counts_counts_each_file_once_and_orders_by_language_text() {
    let mut file_node = node("file", "only_file.ts", "file", 1);
    file_node.kind = NodeKind::File;
    let reader = LayeredTestReader {
        files: vec![
            file("settled.ts", Language::Typescript, 2),
            file("only_file.ts", Language::Typescript, 1),
            file("missing.ts", Language::Typescript, 0),
            file("symbols.js", Language::Javascript, 0),
            file("one.js", Language::Javascript, 1),
        ],
        nodes: vec![
            file_node,
            node("s1", "symbols.js", "first", 1),
            node("s2", "symbols.js", "second", 2),
            node("s3", "one.js", "third", 1),
            node("unlisted", "other.js", "other", 1),
        ],
        ..Default::default()
    };
    assert_eq!(
        reader.parsed_file_counts().unwrap(),
        vec![(Language::Javascript, 2, 2), (Language::Typescript, 3, 1)]
    );
}

#[test]
fn parsed_file_counts_with_no_files_is_empty() {
    let reader = LayeredTestReader {
        nodes: vec![node("a", "orphan.rs", "A", 1)],
        ..Default::default()
    };
    assert!(reader.parsed_file_counts().unwrap().is_empty());
}
