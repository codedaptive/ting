// codechi:test zit
use std::path::Path;

use shared::{FileRecord, IndexHealth, Node, UnresolvedReference};
use store::{DominantFileResult, FileReads, IndexLayer, LayerId, StoreError, SyncReads};

use super::{read_index_status_facts, FrameworkChanges, RESOLVER_FRAMEWORKS_AT_INDEX_KEY, RESOLVER_FRAMEWORKS_NOW_KEY};

struct Reader {
    at_index: Option<&'static str>,
    now: Option<&'static str>,
    health: IndexHealth,
}

impl FileReads for Reader {
    fn index_health(&self) -> Result<IndexHealth, StoreError> {
        Ok(self.health.clone())
    }

    fn file_paths(&self) -> Result<Vec<String>, StoreError> {
        panic!("status must not request file paths")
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
        Ok(match key {
            RESOLVER_FRAMEWORKS_AT_INDEX_KEY => self.at_index,
            RESOLVER_FRAMEWORKS_NOW_KEY => self.now,
            _ => None,
        }.map(str::to_owned))
    }

    fn distinct_node_names(&self) -> Result<Vec<String>, StoreError> { unreachable!() }
    fn pending_references_in_files_after(
        &self, _: &[String], _: i64, _: usize, _: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError> { unreachable!() }
    fn has_synthesized_edges_touching_file(&self, _: &str) -> Result<bool, StoreError> { unreachable!() }
    fn was_synthesis_input(&self, _: &str) -> Result<bool, StoreError> { unreachable!() }
}

#[test]
fn zut_reads_health_and_recorded_frameworks_without_paths() {
    let before = Some(r#"["vue"]"#);
    let current = Some(r#"["rust"]"#);
    for (at_index, now, expected) in [
        (None, None, None),
        (before, None, None),
        (None, current, None),
        (Some("{}"), current, None),
        (before, Some(""), None),
        (before, current, Some(FrameworkChanges {
            added: vec!["rust".into()], removed: vec!["vue".into()],
        })),
    ] {
        let reader = Reader {
            at_index,
            now,
            health: IndexHealth {
                needs_reindex: vec!["missing.rs".into()],
                parse_errors: vec!["broken.rs".into()],
            },
        };
        let facts = read_index_status_facts(&reader, Path::new(".")).unwrap();
        assert_eq!(facts.frameworks_changed, expected, "{at_index:?}, {now:?}");
        assert_eq!(facts.health, reader.health);
    }
}
