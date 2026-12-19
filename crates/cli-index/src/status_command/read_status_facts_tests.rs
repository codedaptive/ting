// codechi:test rit
use super::read_status_facts::read_status_facts;
use super::status_facts::StatusFacts;
use ::repo_state::{PendingChangeCounts, WorktreeIndexMismatch};
use ::shared::{EdgeKind, Language, NodeKind};
use ::store::{CountReads, GraphCounts, IndexLayer, LayerId, StoreError};

struct FakeReader {
    fail_counts: bool,
}

impl CountReads for FakeReader {
    fn counts(&self) -> Result<GraphCounts, StoreError> {
        if self.fail_counts {
            return Err(StoreError::Unreadable {
                path: "/reader-error".into(),
                reason: "counts unavailable".into(),
            });
        }
        Ok(GraphCounts { files: 11, nodes: 23, edges: 37, pending_references: 41 })
    }

    fn node_kind_counts(&self) -> Result<Vec<(NodeKind, usize)>, StoreError> {
        Ok(vec![(NodeKind::TypeAlias, 43), (NodeKind::Class, 47), (NodeKind::EnumMember, 53)])
    }

    fn edge_kind_counts(&self) -> Result<Vec<(EdgeKind, usize)>, StoreError> {
        unimplemented!()
    }

    fn file_language_counts(&self) -> Result<Vec<(Language, usize)>, StoreError> {
        Ok(vec![(Language::Rust, 59), (Language::Javascript, 61), (Language::Go, 67)])
    }

    fn parsed_file_counts(&self) -> Result<Vec<(Language, usize, usize)>, StoreError> {
        Ok(vec![(Language::Go, 3, 2), (Language::Rust, 5, 0), (Language::Yaml, 4, 0), (Language::Xml, 1, 0)])
    }
}

impl IndexLayer for FakeReader {
    fn layer_id(&self) -> LayerId {
        unimplemented!()
    }

    fn revision(&self) -> Result<u64, StoreError> {
        unimplemented!()
    }

    fn content_revision(&self) -> Result<u64, StoreError> {
        unimplemented!()
    }

    fn last_indexed_at(&self) -> Result<Option<i64>, StoreError> {
        Ok(Some(71))
    }
}

#[test]
fn graph_counts_are_mapped_to_their_corresponding_fields() {
    let facts = read_status_facts(&FakeReader { fail_counts: false }, StatusFacts::default()).unwrap();
    assert_eq!((facts.files, facts.nodes, facts.edges, facts.pending_refs), (11, 23, 37, 41));
}

#[test]
fn last_indexed_time_comes_from_the_reader() {
    let facts = read_status_facts(&FakeReader { fail_counts: false }, StatusFacts::default()).unwrap();
    assert_eq!(facts.last_indexed_ms, Some(71));
}

#[test]
fn node_kinds_use_names_sorted_alphabetically() {
    let facts = read_status_facts(&FakeReader { fail_counts: false }, StatusFacts::default()).unwrap();
    assert_eq!(facts.nodes_by_kind, vec![("class".into(), 47), ("enum_member".into(), 53), ("type_alias".into(), 43)]);
}

#[test]
fn file_languages_use_names_sorted_alphabetically() {
    let facts = read_status_facts(&FakeReader { fail_counts: false }, StatusFacts::default()).unwrap();
    assert_eq!(facts.files_by_language, vec![("go".into(), 67), ("javascript".into(), 61), ("rust".into(), 59)]);
}

#[test]
fn parsed_file_counts_keep_symbol_yielding_languages_in_reader_order() {
    let facts = read_status_facts(&FakeReader { fail_counts: false }, StatusFacts::default()).unwrap();
    assert_eq!(facts.parsed_by_language, vec![("go".into(), 2), ("rust".into(), 0)]);
}

#[test]
fn non_graph_fields_pass_through_unchanged() {
    let input = StatusFacts {
        project_path: "/project-input".into(),
        index_path: "/index-input".into(),
        db_bytes: 73,
        wal_bytes: 79,
        wal_heal_threshold: 83,
        changes: PendingChangeCounts { added: 89, modified: 97, removed: 101 },
        search_sidecar_present: true,
        rebuild_in_progress: true,
        mismatch: Some(WorktreeIndexMismatch { worktree_root: "/worktree-input".into(), index_root: "/other-index-input".into() }),
        current_extraction_version: 103,
        ..Default::default()
    };
    let facts = read_status_facts(&FakeReader { fail_counts: false }, input).unwrap();
    assert_eq!(facts.project_path, std::path::PathBuf::from("/project-input"));
    assert_eq!(facts.index_path, std::path::PathBuf::from("/index-input"));
    assert_eq!(facts.db_bytes, 73);
    assert_eq!(facts.wal_bytes, 79);
    assert_eq!(facts.wal_heal_threshold, 83);
    assert_eq!(facts.changes, PendingChangeCounts { added: 89, modified: 97, removed: 101 });
    assert!(facts.search_sidecar_present);
    assert!(facts.rebuild_in_progress);
    assert_eq!(facts.mismatch, Some(WorktreeIndexMismatch { worktree_root: "/worktree-input".into(), index_root: "/other-index-input".into() }));
    assert_eq!(facts.current_extraction_version, 103);
}

#[test]
fn counts_error_is_returned_without_replacement() {
    let result = read_status_facts(&FakeReader { fail_counts: true }, StatusFacts::default());
    match result {
        Err(StoreError::Unreadable { path, reason }) => {
            assert_eq!(path, std::path::PathBuf::from("/reader-error"));
            assert_eq!(reason, "counts unavailable");
        }
        other => panic!("expected the counts error, got {other:?}"),
    }
}
