use shared::{FileRecord, Node, UnresolvedReference};
use store::{DominantFileResult, FileReads, GraphError, StoreError, SyncReads};

pub(crate) struct FakeFileReads;
impl FileReads for FakeFileReads {
    fn all_files(&self) -> Result<Vec<FileRecord>, GraphError> { Ok(vec![]) }
    fn file_by_path(&self, path: &str) -> Result<Option<FileRecord>, GraphError> {
        if path == "broken.ts" {
            return Err(StoreError::Unreadable { path: "/fake/index".into(), reason: "currency read failed".into() }.into());
        }
        Ok(None)
    }
    fn file_hashes(&self) -> Result<Vec<(String, String)>, GraphError> { Ok(vec![]) }
    fn cobol_files_by_stem(&self, _: &str) -> Result<Vec<Node>, GraphError> { Ok(vec![]) }
    fn dominant_file(&self) -> Result<Option<DominantFileResult>, GraphError> { Ok(None) }
}
impl SyncReads for FakeFileReads {
    fn metadata(&self, _: &str) -> Result<Option<String>, GraphError> { Ok(None) }
    fn distinct_node_names(&self) -> Result<Vec<String>, GraphError> { Ok(vec![]) }
    fn pending_references_in_files_after(&self, _: &[String], _: i64, _: usize, _: Option<bool>) -> Result<Vec<UnresolvedReference>, GraphError> { Ok(vec![]) }
    fn has_synthesized_edges_touching_file(&self, _: &str) -> Result<bool, GraphError> { Ok(false) }
    fn was_synthesis_input(&self, _: &str) -> Result<bool, GraphError> { Ok(false) }
}
