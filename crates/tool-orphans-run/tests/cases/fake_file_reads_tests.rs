use shared::{FileRecord, Node, UnresolvedReference};
use store::{DominantFileResult, FileReads, StoreError, SyncReads};

pub(crate) struct FakeFileReads;
impl FileReads for FakeFileReads {
    fn all_files(&self) -> Result<Vec<FileRecord>, StoreError> { Ok(vec![]) }
    fn file_by_path(&self, path: &str) -> Result<Option<FileRecord>, StoreError> {
        if path == "broken.ts" {
            return Err(StoreError::Unreadable { path: "/fake/index".into(), reason: "currency read failed".into() });
        }
        Ok(None)
    }
    fn file_hashes(&self) -> Result<Vec<(String, String)>, StoreError> { Ok(vec![]) }
    fn cobol_files_by_stem(&self, _: &str) -> Result<Vec<Node>, StoreError> { Ok(vec![]) }
    fn dominant_file(&self) -> Result<Option<DominantFileResult>, StoreError> { Ok(None) }
}
impl SyncReads for FakeFileReads {
    fn metadata(&self, _: &str) -> Result<Option<String>, StoreError> { Ok(None) }
    fn distinct_node_names(&self) -> Result<Vec<String>, StoreError> { Ok(vec![]) }
    fn pending_references_in_files_after(&self, _: &[String], _: i64, _: usize, _: Option<bool>) -> Result<Vec<UnresolvedReference>, StoreError> { Ok(vec![]) }
    fn has_synthesized_edges_touching_file(&self, _: &str) -> Result<bool, StoreError> { Ok(false) }
    fn was_synthesis_input(&self, _: &str) -> Result<bool, StoreError> { Ok(false) }
}
