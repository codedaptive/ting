use std::collections::{BTreeSet, HashMap};
use graph_api::GraphError as StoreError;
use tool_blast_radius::{BlastStore, IncomingEdge};
use tool_support::queries_shared::{BlastNode, ChangeStatus, ChangedFile};

pub fn node(id: &str, path: &str, kind: &str, span: &str) -> BlastNode {
    BlastNode {
        id: id.into(),
        name: id.into(),
        path: path.into(),
        kind: kind.into(),
        span: span.into(),
    }
}
pub fn changed(path: &str) -> ChangedFile {
    ChangedFile {
        path: path.into(),
        status: ChangeStatus::Modified,
        old_path: None,
        ranges: vec![],
        hunks: vec![],
        ranges_unread: false,
    }
}
#[derive(Default)]
pub struct FakeStore {
    pub edge_reads: std::cell::Cell<usize>,
    pub node_reads: std::cell::Cell<usize>,
    pub nodes: Vec<BlastNode>,
    pub edges: Vec<IncomingEdge>,
    pub incoming: HashMap<String, BTreeSet<String>>,
    pub degrees: HashMap<String, u32>,
}
impl BlastStore for FakeStore {
    fn file_node(&self, path: &str) -> Result<Option<BlastNode>, StoreError> {
        Ok(self.nodes.iter().find(|n| n.path == path && n.kind == "file").cloned())
    }
    fn symbols_overlapping(&self, path: &str, start: u32, end: u32) -> Result<Vec<BlastNode>, StoreError> {
        let mut nodes: Vec<_> = self
            .nodes
            .iter()
            .filter(|n| n.path == path && n.kind != "file")
            .filter(|n| {
                let bounds: Vec<u32> = n
                    .span
                    .split('-')
                    .filter_map(|s| s.trim_start_matches('L').parse().ok())
                    .collect();
                bounds.len() == 2 && bounds[0] <= end && bounds[1] >= start
            })
            .cloned()
            .collect();
        nodes.sort_by(|a, b| a.span.cmp(&b.span).then(a.id.cmp(&b.id)));
        Ok(nodes)
    }
    fn incoming_edges(&self, ids: &[String], kinds: &[&str]) -> Result<Vec<IncomingEdge>, StoreError> {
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
    fn nodes_by_ids(&self, ids: &[String]) -> Result<Vec<BlastNode>, StoreError> {
        self.node_reads.set(self.node_reads.get() + 1);
        Ok(self.nodes.iter().filter(|n| ids.contains(&n.id)).cloned().collect())
    }
    fn incoming_source_paths(&self, ids: &[String]) -> Result<HashMap<String, BTreeSet<String>>, StoreError> {
        Ok(self
            .incoming
            .iter()
            .filter(|(k, _)| ids.contains(k))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect())
    }
    fn in_degree(&self, ids: &[String]) -> Result<HashMap<String, u32>, StoreError> {
        Ok(self
            .degrees
            .iter()
            .filter(|(k, _)| ids.contains(k))
            .map(|(k, v)| (k.clone(), *v))
            .collect())
    }
}

#[test]
fn fake_satisfies_blast_contract() {
    tool_support_edges::contracts::blast_store(|nodes, edges| {
        let mut store = FakeStore { nodes, edges, ..Default::default() };
        for edge in &store.edges {
            *store.degrees.entry(edge.target.clone()).or_default() += 1;
            if let Some(source) = store.nodes.iter().find(|n| n.id == edge.source) {
                store.incoming.entry(edge.target.clone()).or_default().insert(source.path.clone());
            }
        }
        store
    });
}
