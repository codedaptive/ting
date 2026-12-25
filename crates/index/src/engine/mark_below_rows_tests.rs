// codechi:test zut
use std::collections::BTreeSet;

use super::engine_test_support::call;
use super::incoming_edge::IncomingEdge;
use super::mark_below_rows::mark_below_rows;
use ::shared::{Edge, EdgeKind, Language, ReferenceKind};
use ::store::layer_file::LayerHides;
use ::store::{EdgeKey, ReferenceKey};

#[test]
fn only_an_edge_that_cannot_be_the_layers_own_row_is_marked_below() {
    let held = BTreeSet::from(["held.rs".to_string()]);
    let hides = LayerHides {
        held_paths: Vec::new(),
        tombstones: Vec::new(),
        pairs: Vec::new(),
        hidden_edges: vec![EdgeKey {
            source: "rebound".into(),
            target: "elsewhere".into(),
            kind: EdgeKind::Calls,
            line: Some(3),
            col: Some(7),
        }],
        hidden_references: vec![ReferenceKey {
            from_node_id: "bound".into(),
            reference_name: "keep".into(),
            reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
            line: 5,
            col: 9,
        }],
    };
    for (message, source_file, source, line, column, below) in [
        ("the source is in a held path", "held.rs", "h1", 1, 0, false),
        ("the site is a hidden edge's", "a.rs", "rebound", 3, 7, false),
        ("the site is a hidden reference's", "a.rs", "bound", 5, 9, false),
        ("a hidden edge's source at another line", "a.rs", "rebound", 4, 7, true),
        ("a hidden reference's source at another column", "a.rs", "bound", 5, 8, true),
        ("nothing matches", "a.rs", "a1", 1, 0, true),
    ] {
        let mut incoming = [IncomingEdge {
            edge: Edge { line: Some(line), column: Some(column), ..call(source, "target", Some("keep")) },
            source_file: source_file.into(),
            source_language: Language::Rust,
            below: false,
        }];
        mark_below_rows(&held, &hides, &mut incoming);
        assert_eq!(incoming[0].below, below, "{message}");
    }
}
