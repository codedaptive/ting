use super::ColdContext;
use ::shared::{Edge, FileRecord, Node, UnresolvedReference};
use ::source_files::DiskFileSource;
use std::path::Path;
use std::sync::Arc;

impl ColdContext {
    pub fn new(
        root: &Path,
        raw_nodes: &[Node],
        raw_files: &[FileRecord],
        extracted_edges: &[Edge],
        initial_refs: &[UnresolvedReference],
    ) -> Self {
        Self::with_source(
            root,
            raw_nodes,
            raw_files,
            extracted_edges,
            initial_refs,
            Arc::new(DiskFileSource),
        )
    }
}
