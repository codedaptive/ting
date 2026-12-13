use cli_index_report::read_status_facts;
use cli_index_report::StatusFacts;
use ::shared::{EdgeKind, Language, NodeKind};
use ::store::{CountReads, GraphCounts, IndexLayer, LayerId, GraphError, StoreError};

struct FakeReader {
    fail_counts: bool,
}

impl CountReads for FakeReader {
    fn counts(&self) -> Result<GraphCounts, GraphError> {
        if self.fail_counts {
            return Err(StoreError::Unreadable {
                path: "/reader-error".into(),
                reason: "counts unavailable".into(),
            }.into());
        }
        Ok(GraphCounts { files: 11, nodes: 23, edges: 37, pending_references: 41 })
    }

    fn node_kind_counts(&self) -> Result<Vec<(NodeKind, usize)>, GraphError> {
        Ok(vec![(NodeKind::TypeAlias, 43), (NodeKind::Class, 47), (NodeKind::EnumMember, 53)])
    }

    fn edge_kind_counts(&self) -> Result<Vec<(EdgeKind, usize)>, GraphError> {
        unimplemented!()
    }

    fn file_language_counts(&self) -> Result<Vec<(Language, usize)>, GraphError> {
        Ok(vec![(Language::Rust, 59), (Language::Javascript, 61), (Language::Go, 67)])
    }

    fn parsed_file_counts(&self) -> Result<Vec<(Language, usize, usize)>, GraphError> {
        Ok(vec![(Language::Go, 3, 2), (Language::Rust, 5, 0), (Language::Yaml, 4, 0), (Language::Xml, 1, 0)])
    }
}

impl IndexLayer for FakeReader {
    fn layer_id(&self) -> LayerId {
        unimplemented!()
    }

    fn revision(&self) -> Result<u64, GraphError> {
        unimplemented!()
    }

    fn content_revision(&self) -> Result<u64, GraphError> {
        unimplemented!()
    }

    fn last_indexed_at(&self) -> Result<Option<i64>, GraphError> {
        Ok(Some(71))
    }
}

#[test]
fn status_uses_one_snapshot_with_sorted_counts_and_parsed_languages_in_reader_order() {
    let facts = read_status_facts(&FakeReader { fail_counts: false }, StatusFacts::default()).unwrap();
    assert_eq!(facts.last_indexed_ms, Some(71));
    assert_eq!((facts.files, facts.nodes, facts.edges, facts.pending_refs), (11, 23, 37, 41));
    assert_eq!(facts.nodes_by_kind, vec![("class".into(), 47), ("enum_member".into(), 53), ("type_alias".into(), 43)]);
    assert_eq!(facts.files_by_language, vec![("go".into(), 67), ("javascript".into(), 61), ("rust".into(), 59)]);
    assert_eq!(facts.parsed_by_language, vec![("go".into(), 2), ("rust".into(), 0)]);
}

#[test]
fn counts_error_is_returned_without_replacement() {
    let result = read_status_facts(&FakeReader { fail_counts: true }, StatusFacts::default());
    match result {
        Err(StoreError::Graph(GraphError::Unreadable(message))) => {
            assert_eq!(message, StoreError::Unreadable {
                path: "/reader-error".into(), reason: "counts unavailable".into()
            }.to_string());
        }
        other => panic!("expected the counts error, got {other:?}"),
    }
}
