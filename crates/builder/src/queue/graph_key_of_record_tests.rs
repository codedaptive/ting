// codechi:test zut
use std::path::PathBuf;

use super::GraphKey;
use ::store::registry::{GraphRecord, StoreState};

#[test]
fn a_records_key_is_its_repository_commit_parent_and_scope() {
    for parent in [None, Some("parent-identity")] {
        let record = GraphRecord {
            search_generation: 0,
            superseded_search_index_files: Vec::new(),
            graph_id: 7,
            identity: Some("identity".into()),
            repository: "/repo/.git".into(),
            commit: "c1".into(),
            parent: parent.map(str::to_owned),
            scope_digest: "scope".into(),
            file: PathBuf::from("/graphs/identity.db"),
            search_index_file: PathBuf::from("/graphs/identity.search"),
            state: StoreState::Published,
            branches: vec!["main".into()],
            last_used_at: None,
            unreferenced_since: None,
        };
        let expected = GraphKey {
            repository: "/repo/.git".into(),
            commit: "c1".into(),
            parent: parent.map(str::to_owned),
            scope_digest: "scope".into(),
        };
        assert_eq!(GraphKey::of_record(&record), expected, "{parent:?}");
    }
}
