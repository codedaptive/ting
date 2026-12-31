use super::{
    cold_file_index::ColdFileIndex, cold_node_index::ColdNodeIndex, cold_nodes::cold_nodes,
    insert_supertype_edge::insert_supertype_edge, sharded_cache::ShardedCache, ColdContext,
};
use ::shared::{Edge, EdgeKind, FileRecord, FileSource, Node, ReferenceKind, UnresolvedReference};
use ::store::reference_tail::reference_name_tail;
use std::collections::HashMap;
use std::path::Path;
use std::sync::{atomic::AtomicU64, Arc, RwLock};

impl ColdContext {
    pub fn with_source(
        root: &Path,
        raw_nodes: &[Node],
        raw_files: &[FileRecord],
        extracted_edges: &[Edge],
        initial_refs: &[UnresolvedReference],
        source: Arc<dyn FileSource>,
    ) -> Self {
        let mut supertype_edges: HashMap<String, Vec<Edge>> = HashMap::new();
        let mut import_sources: HashMap<String, Vec<String>> = HashMap::new();
        for edge in extracted_edges {
            if edge.kind == EdgeKind::Imports {
                import_sources.entry(edge.target.clone()).or_default().push(edge.source.clone());
                continue;
            }
            insert_supertype_edge(&mut supertype_edges, edge);
        }
        let mut unresolved_supertype_refs: HashMap<String, Vec<(i64, String)>> = HashMap::new();
        let nodes = ColdNodeIndex::new(cold_nodes(raw_nodes), raw_files.len());
        let mut failed_import_files: HashMap<String, Vec<String>> = HashMap::new();
        for r in initial_refs {
            if r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports) {
                if let Some(file) = r.file_path.as_ref().or_else(|| {
                    nodes.nodes_by_id.get(&r.from_node_id).map(|node| &node.file_path)
                }) {
                    let tail = reference_name_tail(&r.reference_name, Some(r.reference_kind.as_str()));
                    failed_import_files.entry(tail).or_default().push(file.clone());
                }
                continue;
            }
            if let (ReferenceKind::Edge(EdgeKind::Extends | EdgeKind::Implements), Some(row_id)) =
                (r.reference_kind, r.row_id)
            {
                unresolved_supertype_refs
                    .entry(r.from_node_id.clone())
                    .or_default()
                    .push((row_id, r.reference_name.clone()));
            }
        }

        ColdContext {
            root: root.to_path_buf(),
            source,
            nodes,
            files: ColdFileIndex::new(raw_files),
            file_text: ShardedCache::new(),
            file_lines: ShardedCache::new(),
            file_exists_cache: ShardedCache::new(),
            is_directory_cache: ShardedCache::new(),
            list_directories_cache: ShardedCache::new(),
            import_sources,
            failed_import_files,
            supertype_edges: RwLock::new(supertype_edges),
            unresolved_supertype_refs: RwLock::new(unresolved_supertype_refs),
            supertype_generation: AtomicU64::new(0),
        }
    }
}
