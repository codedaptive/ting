use super::ColdContext;
use ::shared::{Edge, FileRecord, FileSource, Node, UnresolvedReference};
use std::path::Path;
use std::sync::Arc;

impl ColdContext {
    pub fn with_source(
        root: &Path,
        raw_nodes: &[Node],
        raw_files: &[FileRecord],
        extracted_edges: &[Edge],
        initial_refs: &[UnresolvedReference],
        source: Arc<dyn FileSource>,
    ) -> Self {
        let mut context = Self::new(root, raw_nodes, raw_files, extracted_edges, initial_refs);
        context.source = Some(source);
        context
    }
}
