use graph_data::{BatchReport, GraphError, NameSubstringMatch, NameSubstringOptions, ReplaceReport, StoreBatch};
use graph_api::{EdgeReads, FileWrites, NodeReads};
use graph_memory::MemoryGraph;
use shared_model::{Edge, EdgeKind, Node, NodeKind};
use std::cell::{OnceCell, RefCell};

/// Record batched lookups and inject failures at individual read boundaries.
/// The first operation loads the seed rows. Later writes and deletions persist.
#[derive(Default)]
pub struct Observed {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub fail_name: bool,
    pub fail_file: bool,
    pub fail_ids: bool,
    pub fail_edges: bool,
    pub frontiers: RefCell<Vec<Vec<String>>>,
    pub batches: RefCell<Vec<Vec<String>>>,
    pub graph: OnceCell<MemoryGraph>,
}

type Read<T> = Result<T, GraphError>;

impl Observed {
    fn rows(&self) -> &MemoryGraph {
        self.graph.get_or_init(|| {
            let graph = MemoryGraph::default();
            graph.write_batch(&StoreBatch {
                nodes: &self.nodes, edges: &self.edges, ..Default::default()
            }).unwrap();
            graph
        })
    }
}

impl NodeReads for Observed {
    fn node_by_id(&self, id: &str) -> Read<Option<Node>> {
        self.rows().node_by_id(id)
    }
    fn nodes_by_ids(&self, ids: &[&str]) -> Read<Vec<Node>> {
        self.batches.borrow_mut().push(ids.iter().map(|s| s.to_string()).collect());
        if self.fail_ids { return Err(GraphError::ReadOnly); }
        self.rows().nodes_by_ids(ids)
    }
    fn nodes_by_file(&self, file: &str) -> Read<Vec<Node>> {
        if self.fail_file { return Err(GraphError::Backend("file-error".into())); }
        self.rows().nodes_by_file(file)
    }
    fn nodes_by_name(&self, name: &str) -> Read<Vec<Node>> {
        if self.fail_name { return Err(GraphError::Backend("name-error".into())); }
        self.rows().nodes_by_name(name)
    }
    fn nodes_by_qualified_name(&self, name: &str) -> Read<Vec<Node>> {
        self.rows().nodes_by_qualified_name(name)
    }
    fn nodes_by_lower_name(&self, name: &str) -> Read<Vec<Node>> {
        self.rows().nodes_by_lower_name(name)
    }
    fn nodes_by_kind(&self, kind: NodeKind) -> Read<Vec<Node>> {
        self.rows().nodes_by_kind(kind)
    }
    fn nodes_by_name_prefix(&self, prefix: &str, limit: usize) -> Read<Vec<Node>> {
        self.rows().nodes_by_name_prefix(prefix, limit)
    }
    fn nodes_by_name_substring(&self, term: &str, options: &NameSubstringOptions) -> Read<Vec<NameSubstringMatch>> {
        self.rows().nodes_by_name_substring(term, options)
    }
}

impl EdgeReads for Observed {
    fn edges_out(&self, id: &str, kinds: &[EdgeKind]) -> Read<Vec<Edge>> {
        self.rows().edges_out(id, kinds)
    }
    fn edges_in(&self, id: &str, kinds: &[EdgeKind]) -> Read<Vec<Edge>> {
        self.rows().edges_in(id, kinds)
    }
    fn edges_out_of(&self, ids: &[&str], kinds: &[EdgeKind]) -> Read<Vec<Edge>> {
        self.rows().edges_out_of(ids, kinds)
    }
    fn edges_into(&self, ids: &[&str], kinds: &[EdgeKind]) -> Read<Vec<Edge>> {
        if !kinds.is_empty() {
            self.frontiers.borrow_mut().push(ids.iter().map(|s| s.to_string()).collect());
        }
        self.rows().edges_into(ids, kinds)
    }
    fn edges_of_kind(&self, kinds: &[EdgeKind]) -> Read<Vec<Edge>> {
        if self.fail_edges { return Err(GraphError::Backend("edge-error".into())); }
        self.rows().edges_of_kind(kinds)
    }
}

impl FileWrites for Observed {
    fn write_batch(&self, batch: &StoreBatch<'_>) -> Read<BatchReport> {
        self.rows().write_batch(batch)
    }
    fn replace_file_rows(&self, paths: &[&str], batch: &StoreBatch<'_>) -> Read<ReplaceReport> {
        self.rows().replace_file_rows(paths, batch)
    }
    fn delete_file_rows(&self, path: &str) -> Read<usize> {
        self.rows().delete_file_rows(path)
    }
}
