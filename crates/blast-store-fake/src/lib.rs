//! In-memory blast queries over the caller's graph.
use std::collections::{BTreeSet, HashMap};
use graph_data::GraphError;
use blast_store_api::{BlastNode, BlastStore, IncomingEdge};

/// Nodes and edges are the only graph inputs. Read counters observe traversal costs.
#[derive(Default)]
pub struct FakeStore {
    pub fail_file: bool,
    pub edge_reads: std::cell::Cell<usize>,
    pub node_reads: std::cell::Cell<usize>,
    pub nodes: Vec<BlastNode>,
    pub edges: Vec<IncomingEdge>,
}
impl BlastStore for FakeStore {
    fn file_node(&self, path: &str) -> Result<Option<BlastNode>, GraphError> {
        Ok(self.nodes.iter().find(|n| n.path == path && n.kind == "file").cloned())
    }
    fn symbols_overlapping(&self, path: &str, start: u32, end: u32) -> Result<Vec<BlastNode>, GraphError> {
        if self.fail_file { return Err(GraphError::Backend("file-error".into())); }
        let mut matches: Vec<_> = self.nodes.iter().filter_map(|node| {
            if node.path != path || matches!(node.kind.as_str(), "file" | "import" | "export" | "parameter" | "route") {
                return None;
            }
            let (first, last) = node.span.strip_prefix('L')?.split_once("-L")?;
            let first: u32 = first.parse().ok()?;
            let last: u32 = last.parse().ok()?;
            (first <= end && last >= start).then_some((first, std::cmp::Reverse(last), node))
        }).collect();
        matches.sort_by_key(|(first, last, node)| (*first, *last, &node.id));
        Ok(matches.into_iter().map(|(_, _, node)| node.clone()).collect())
    }
    fn incoming_edges(&self, ids: &[String], kinds: &[&str]) -> Result<Vec<IncomingEdge>, GraphError> {
        self.edge_reads.set(self.edge_reads.get() + 1);
        let mut edges: Vec<_> = self
            .edges
            .iter()
            .filter(|e| ids.contains(&e.target) && kinds.contains(&e.kind.as_str()))
            .cloned()
            .collect();
        edges.sort_by(|a, b| (&a.target, &a.kind, &a.source).cmp(&(&b.target, &b.kind, &b.source)));
        Ok(edges)
    }
    fn nodes_by_ids(&self, ids: &[String]) -> Result<Vec<BlastNode>, GraphError> {
        self.node_reads.set(self.node_reads.get() + 1);
        Ok(self.nodes.iter().filter(|n| ids.contains(&n.id)).cloned().collect())
    }
    fn incoming_source_paths(&self, ids: &[String]) -> Result<HashMap<String, BTreeSet<String>>, GraphError> {
        let mut paths = HashMap::<String, BTreeSet<String>>::new();
        for edge in self.edges.iter().filter(|e| ids.contains(&e.target)) {
            if let Some(source) = self.nodes.iter().find(|n| n.id == edge.source) {
                paths.entry(edge.target.clone()).or_default().insert(source.path.clone());
            }
        }
        Ok(paths)
    }

    fn in_degree(&self, ids: &[String]) -> Result<HashMap<String, u32>, GraphError> {
        let mut degrees = HashMap::new();
        for edge in self.edges.iter().filter(|e| ids.contains(&e.target)) {
            *degrees.entry(edge.target.clone()).or_default() += 1;
        }
        Ok(degrees)
    }
}

/// A blast row whose display name is its id.
pub fn node(id: &str, path: &str, kind: &str, span: &str) -> BlastNode {
    BlastNode {
        id: id.into(),
        name: id.into(),
        path: path.into(),
        kind: kind.into(),
        span: span.into(),
    }
}
