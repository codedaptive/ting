// codechi:test zit
use std::cell::Cell;

use shared::{FileRecord, IndexHealth, Node, UnresolvedReference};
use store::{DominantFileResult, FileReads, IndexLayer, LayerId, StoreError, SyncReads};

use super::{read_index_status_facts, RESOLVER_FRAMEWORKS_AT_INDEX_KEY};

struct Reader {
    frameworks: Option<&'static str>,
    fail_paths: bool,
    calls: Cell<usize>,
    health: IndexHealth,
}

impl FileReads for Reader {
    fn index_health(&self) -> Result<IndexHealth, StoreError> {
        Ok(self.health.clone())
    }

    fn file_paths(&self) -> Result<Vec<String>, StoreError> {
        self.calls.set(self.calls.get() + 1);
        if self.fail_paths {
            return Err(StoreError::ReadOnly);
        }
        Ok(vec![])
    }

    fn all_files(&self) -> Result<Vec<FileRecord>, StoreError> { panic!("all_files") }
    fn file_by_path(&self, _: &str) -> Result<Option<FileRecord>, StoreError> { panic!("file_by_path") }
    fn file_hashes(&self) -> Result<Vec<(String, String)>, StoreError> { unreachable!() }
    fn cobol_files_by_stem(&self, _: &str) -> Result<Vec<Node>, StoreError> { unreachable!() }
    fn dominant_file(&self) -> Result<Option<DominantFileResult>, StoreError> { unreachable!() }
}

impl IndexLayer for Reader {
    fn last_indexed_at(&self) -> Result<Option<i64>, StoreError> { Ok(None) }
    fn layer_id(&self) -> LayerId { unreachable!() }
    fn revision(&self) -> Result<u64, StoreError> { unreachable!() }
    fn content_revision(&self) -> Result<u64, StoreError> { unreachable!() }
}

impl SyncReads for Reader {
    fn metadata(&self, key: &str) -> Result<Option<String>, StoreError> {
        Ok(self.frameworks.filter(|_| key == RESOLVER_FRAMEWORKS_AT_INDEX_KEY).map(str::to_owned))
    }

    fn distinct_node_names(&self) -> Result<Vec<String>, StoreError> { unreachable!() }
    fn pending_references_in_files_after(
        &self, _: &[String], _: i64, _: usize, _: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError> { unreachable!() }
    fn has_synthesized_edges_touching_file(&self, _: &str) -> Result<bool, StoreError> { unreachable!() }
    fn was_synthesis_input(&self, _: &str) -> Result<bool, StoreError> { unreachable!() }
}

#[test]
fn zut_reads_health_and_requests_paths_only_for_framework_detection() {
    let root = std::env::temp_dir().join(format!("ting-status-facts-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    for (frameworks, fail_paths, calls) in [(None, false, 0), (Some("[]"), false, 1), (Some("[]"), true, 1)] {
        let reader = Reader {
            frameworks,
            fail_paths,
            calls: Cell::new(0),
            health: IndexHealth {
                needs_reindex: vec!["missing.rs".into()],
                parse_errors: vec!["broken.rs".into()],
            },
        };
        let result = read_index_status_facts(&reader, &root);
        assert_eq!(reader.calls.get(), calls, "{frameworks:?}, fail_paths={fail_paths}");
        if fail_paths {
            assert!(matches!(result, Err(StoreError::ReadOnly)));
        } else {
            assert_eq!(result.unwrap().health, reader.health);
        }
    }
    std::fs::remove_dir(root).unwrap();
}
