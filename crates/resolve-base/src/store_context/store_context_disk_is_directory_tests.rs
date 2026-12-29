use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use super::{MemoBounds, StoreContext};
use crate::context::ResolutionContext;
use ::shared::{DirListing, DirState, Edge, EdgeKind, FileMetadata, FileRead, FileRecord, FileRequest, FileSource, FileSourceError, Language, Node, NodeKind, ReferenceKind, UnnamedEntry, UnresolvedReference};
use ::store::{CountReads, DominantFileResult, EdgeReads, FileReads, GraphCounts, NameSubstringMatch, NameSubstringOptions, NodeReads, ReferenceReads, StoreError, SyncReads};

struct NoReads;

impl NodeReads for NoReads {
    fn node_by_id(&self, _: &str) -> Result<Option<Node>, StoreError> { panic!("unexpected store read") }
    fn nodes_by_ids(&self, _: &[&str]) -> Result<Vec<Node>, StoreError> { panic!("unexpected store read") }
    fn nodes_by_file(&self, _: &str) -> Result<Vec<Node>, StoreError> { panic!("unexpected store read") }
    fn nodes_by_name(&self, _: &str) -> Result<Vec<Node>, StoreError> { panic!("unexpected store read") }
    fn nodes_by_qualified_name(&self, _: &str) -> Result<Vec<Node>, StoreError> { panic!("unexpected store read") }
    fn nodes_by_lower_name(&self, _: &str) -> Result<Vec<Node>, StoreError> { panic!("unexpected store read") }
    fn nodes_by_kind(&self, _: NodeKind) -> Result<Vec<Node>, StoreError> { panic!("unexpected store read") }
    fn nodes_by_name_prefix(&self, _: &str, _: usize) -> Result<Vec<Node>, StoreError> { panic!("unexpected store read") }
    fn nodes_by_name_substring(&self, _: &str, _: &NameSubstringOptions) -> Result<Vec<NameSubstringMatch>, StoreError> { panic!("unexpected store read") }
}

impl FileReads for NoReads {
    fn all_files(&self) -> Result<Vec<FileRecord>, StoreError> { panic!("unexpected store read") }
    fn file_by_path(&self, _: &str) -> Result<Option<FileRecord>, StoreError> { panic!("unexpected store read") }
    fn file_hashes(&self) -> Result<Vec<(String, String)>, StoreError> { panic!("unexpected store read") }
    fn cobol_files_by_stem(&self, _: &str) -> Result<Vec<Node>, StoreError> { panic!("unexpected store read") }
    fn dominant_file(&self) -> Result<Option<DominantFileResult>, StoreError> { panic!("unexpected store read") }
}

impl EdgeReads for NoReads {
    fn edges_out(&self, _: &str, _: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> { panic!("unexpected store read") }
    fn edges_in(&self, _: &str, _: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> { panic!("unexpected store read") }
    fn edges_out_of(&self, _: &[&str], _: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> { panic!("unexpected store read") }
    fn edges_into(&self, _: &[&str], _: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> { panic!("unexpected store read") }
    fn edges_of_kind(&self, _: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> { panic!("unexpected store read") }
}

impl ReferenceReads for NoReads {
    fn references_from(&self, _: &str, _: &[ReferenceKind]) -> Result<Vec<UnresolvedReference>, StoreError> { panic!("unexpected store read") }
    fn pending_references_after(&self, _: i64, _: usize, _: Option<bool>) -> Result<Vec<UnresolvedReference>, StoreError> { panic!("unexpected store read") }
    fn failed_references_named(&self, _: &[&str]) -> Result<Vec<(UnresolvedReference, Node)>, StoreError> { panic!("unexpected store read") }
    fn failed_references_from_nodes(&self, _: &[&str], _: &[ReferenceKind]) -> Result<Vec<UnresolvedReference>, StoreError> { panic!("unexpected store read") }
}

impl SyncReads for NoReads {
    fn metadata(&self, _: &str) -> Result<Option<String>, StoreError> { panic!("unexpected store read") }
    fn distinct_node_names(&self) -> Result<Vec<String>, StoreError> { panic!("unexpected store read") }
    fn pending_references_in_files_after(&self, _: &[String], _: i64, _: usize, _: Option<bool>) -> Result<Vec<UnresolvedReference>, StoreError> { panic!("unexpected store read") }
    fn has_synthesized_edges_touching_file(&self, _: &str) -> Result<bool, StoreError> { panic!("unexpected store read") }
    fn was_synthesis_input(&self, _: &str) -> Result<bool, StoreError> { panic!("unexpected store read") }
}

impl CountReads for NoReads {
    fn counts(&self) -> Result<GraphCounts, StoreError> { panic!("unexpected store read") }
    fn node_kind_counts(&self) -> Result<Vec<(NodeKind, usize)>, StoreError> { panic!("unexpected store read") }
    fn edge_kind_counts(&self) -> Result<Vec<(EdgeKind, usize)>, StoreError> { panic!("unexpected store read") }
    fn file_language_counts(&self) -> Result<Vec<(Language, usize)>, StoreError> { panic!("unexpected store read") }
    fn parsed_file_counts(&self) -> Result<Vec<(Language, usize, usize)>, StoreError> { panic!("unexpected store read") }
}

#[derive(Default)]
struct DirectorySource { reads: Mutex<Vec<PathBuf>> }

impl FileSource for DirectorySource {
    fn read_files(&self, _: &[FileRequest], _: u64) -> Vec<Result<FileRead, FileSourceError>> { panic!("unexpected read") }
    fn list_directory(&self, _: &Path) -> Result<DirListing, FileSourceError> { panic!("unexpected listing") }
    fn unnamed_paths(&self, _: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> { panic!("unexpected listing") }
    fn is_dir(&self, path: &Path) -> bool { self.dir_state(path) == DirState::Dir }
    fn dir_state(&self, path: &Path) -> DirState {
        self.reads.lock().unwrap().push(path.to_path_buf());
        match path.file_name().and_then(|name| name.to_str()) {
            Some("dir") => DirState::Dir,
            Some("unread") => DirState::NotRead,
            _ => DirState::NotDir,
        }
    }
    fn canonicalize(&self, _: &Path) -> Result<PathBuf, FileSourceError> { panic!("unexpected canonicalize") }
    fn metadata(&self, _: &Path) -> Result<FileMetadata, FileSourceError> { panic!("unexpected metadata") }
    fn symlink_metadata(&self, _: &Path) -> Result<FileMetadata, FileSourceError> { panic!("unexpected metadata") }
    fn read_link(&self, _: &Path) -> Result<PathBuf, FileSourceError> { panic!("unexpected link") }
}

#[test]
fn zut_store_dir_state_preserves_source_evidence() {
    for (bounds, expected_reads) in [(MemoBounds::default(), 1), (MemoBounds::none(), 4)] {
        for (path, expected, is_dir) in [
            ("dir", DirState::Dir, true),
            ("missing", DirState::NotDir, false),
            ("unread", DirState::NotRead, false),
        ] {
            let source = Arc::new(DirectorySource::default());
            let ctx = StoreContext::with_source(&NoReads, "/project", bounds, source.clone());
            for _ in 0..2 {
                assert_eq!(ctx.dir_state(path), expected, "{path}");
                assert_eq!(ctx.is_directory(path), is_dir, "{path}");
            }
            assert_eq!(*source.reads.lock().unwrap(), vec![PathBuf::from("/project").join(path); expected_reads], "{path}");
        }
    }
}
