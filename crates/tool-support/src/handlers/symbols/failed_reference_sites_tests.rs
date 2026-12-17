// codechi:test rit
use ::shared::EdgeKind;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
use ::shared::UnresolvedReference;
use crate::handlers::test_graph::symbol;

use super::failed_reference_sites::failed_reference_sites;

/// A failed call reference at `line`, in `file_path`, from a node stored in `from_path`.
fn row(file_path: Option<&str>, line: u32, from_path: &str) -> (UnresolvedReference, Node) {
    let reference = UnresolvedReference {
        from_node_id: "from".into(),
        reference_name: "s.is_match".into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
        line,
        column: 4,
        file_path: file_path.map(str::to_owned),
        language: None,
        candidates: None,
        row_id: None,
    };
    (reference, symbol("from", NodeKind::Function, "matches", from_path, 1))
}

#[test]
fn zut_failed_reference_sites_sort_by_path_then_line() {
    let rows = vec![
        row(Some("src/lib.rs"), 26, "src/lib.rs"),
        row(Some("src/a.rs"), 30, "src/a.rs"),
        row(Some("src/lib.rs"), 24, "src/lib.rs"),
        row(Some("src/a.rs"), 2, "src/a.rs"),
    ];
    assert_eq!(
        failed_reference_sites(rows),
        [
            ("src/a.rs".to_owned(), 2),
            ("src/a.rs".to_owned(), 30),
            ("src/lib.rs".to_owned(), 24),
            ("src/lib.rs".to_owned(), 26),
        ]
    );
}

#[test]
fn zut_failed_reference_sites_lines_sort_as_numbers() {
    let rows = vec![
        row(Some("src/lib.rs"), 24, "src/lib.rs"),
        row(Some("src/lib.rs"), 9, "src/lib.rs"),
    ];
    assert_eq!(
        failed_reference_sites(rows),
        [("src/lib.rs".to_owned(), 9), ("src/lib.rs".to_owned(), 24)]
    );
}

#[test]
fn zut_failed_reference_sites_take_the_from_nodes_path_when_the_reference_has_none() {
    let rows = vec![
        row(None, 7, "src/none.rs"),
        row(Some(""), 3, "src/empty.rs"),
        row(Some("src/own.rs"), 5, "src/other.rs"),
    ];
    assert_eq!(
        failed_reference_sites(rows),
        [
            ("src/empty.rs".to_owned(), 3),
            ("src/none.rs".to_owned(), 7),
            ("src/own.rs".to_owned(), 5),
        ]
    );
}
