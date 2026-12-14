//! `BlastStore` for `BlastStoreOver`: the fork's SQL queries (store.ts `storeOver`) answered from `NodeReads` and
//! `EdgeReads`.

use blast_store_api::{BlastNode, BlastStore, IncomingEdge};
use std::collections::{BTreeSet, HashMap};

use ::shared::{Edge, EdgeKind, Node, NodeKind};
use graph_api::{EdgeReads, NodeReads, GraphError};

use crate::{is_candidate_edge, BlastStoreOver};

/// Node kinds never offered as seeds (fork store.ts `NON_SEED_KINDS`). `file` is seeded separately by the walk;
/// `import`, `export` and `parameter` nodes sit inside the symbol a reader means and would win the innermost rule
/// over it; `route` nodes are framework-synthesized, not code a diff edits.
const NON_SEED_KINDS: [NodeKind; 5] =
    [NodeKind::File, NodeKind::Import, NodeKind::Export, NodeKind::Parameter, NodeKind::Route];

impl<R: NodeReads + EdgeReads + ?Sized> BlastStore for BlastStoreOver<'_, R> {
    fn file_node(&self, path: &str) -> Result<Option<BlastNode>, GraphError> {
        // File node ids are `file:<path>` (extraction).
        let node = self.reads.node_by_id(&format!("file:{path}"))?;
        Ok(node.filter(|n| n.kind == NodeKind::File).map(blast_node))
    }

    fn symbols_overlapping(&self, path: &str, start: u32, end: u32) -> Result<Vec<BlastNode>, GraphError> {
        let mut nodes: Vec<Node> = self
            .reads
            .nodes_by_file(path)?
            .into_iter()
            .filter(|n| n.start_line <= end && n.end_line >= start && !NON_SEED_KINDS.contains(&n.kind))
            .collect();
        // Outermost first at a shared start line, so the seeds read top to bottom.
        nodes.sort_by(|a, b| {
            a.start_line.cmp(&b.start_line).then(b.end_line.cmp(&a.end_line)).then(a.id.cmp(&b.id))
        });
        Ok(nodes.into_iter().map(blast_node).collect())
    }

    fn incoming_edges(&self, target_ids: &[String], kinds: &[&str]) -> Result<Vec<IncomingEdge>, GraphError> {
        // An unknown kind matches no edge, and an empty kind list would read every kind, so none parsed is none read.
        let kinds: Vec<EdgeKind> = kinds.iter().filter_map(|k| k.parse().ok()).collect();
        if target_ids.is_empty() || kinds.is_empty() {
            return Ok(Vec::new());
        }
        let edges = self.reads.edges_into(&as_strs(target_ids), &kinds)?;
        let ends: BTreeSet<&str> = edges.iter().flat_map(|e| [e.source.as_str(), e.target.as_str()]).collect();
        let files = file_paths(self.reads, &ends.into_iter().collect::<Vec<_>>())?;
        let file_of = |id: &str| files.get(id).map(String::as_str);
        let mut out: Vec<IncomingEdge> = edges
            .iter()
            .map(|e| IncomingEdge {
                source: e.source.clone(),
                target: e.target.clone(),
                kind: e.kind.as_str().to_owned(),
                questionable: is_candidate_edge(
                    e.kind,
                    e.metadata.as_ref(),
                    file_of(&e.source),
                    file_of(&e.target),
                ),
            })
            .collect();
        // Byte order, as SQLite's BINARY collation sorts the fork's rows.
        out.sort_by(|a, b| (&a.target, &a.kind, &a.source).cmp(&(&b.target, &b.kind, &b.source)));
        Ok(out)
    }

    fn nodes_by_ids(&self, ids: &[String]) -> Result<Vec<BlastNode>, GraphError> {
        Ok(self.reads.nodes_by_ids(&as_strs(ids))?.into_iter().map(blast_node).collect())
    }

    fn incoming_source_paths(
        &self,
        target_ids: &[String],
    ) -> Result<HashMap<String, BTreeSet<String>>, GraphError> {
        let edges = every_edge_into(self.reads, target_ids)?;
        let sources: BTreeSet<&str> = edges.iter().map(|e| e.source.as_str()).collect();
        let files = file_paths(self.reads, &sources.into_iter().collect::<Vec<_>>())?;
        let mut out: HashMap<String, BTreeSet<String>> = HashMap::new();
        // An edge whose source node is not in the index is dropped, as the fork's join drops it.
        for edge in &edges {
            if let Some(path) = files.get(&edge.source) {
                out.entry(edge.target.clone()).or_default().insert(path.clone());
            }
        }
        Ok(out)
    }

    fn in_degree(&self, target_ids: &[String]) -> Result<HashMap<String, u32>, GraphError> {
        let mut out: HashMap<String, u32> = HashMap::new();
        for edge in every_edge_into(self.reads, target_ids)? {
            *out.entry(edge.target).or_default() += 1;
        }
        Ok(out)
    }
}

/// Incoming edges of every kind (an empty kind list reads them all); no targets, no edges.
fn every_edge_into<R: EdgeReads + ?Sized>(reads: &R, target_ids: &[String]) -> Result<Vec<Edge>, GraphError> {
    if target_ids.is_empty() {
        return Ok(Vec::new());
    }
    Ok(reads.edges_into(&as_strs(target_ids), &[])?)
}

/// The file path of each id's node; an id with no node is absent, as SQL's NULL.
fn file_paths<R: NodeReads + ?Sized>(reads: &R, ids: &[&str]) -> Result<HashMap<String, String>, GraphError> {
    Ok(reads.nodes_by_ids(ids)?.into_iter().map(|n| (n.id, n.file_path)).collect())
}

fn as_strs(ids: &[String]) -> Vec<&str> {
    ids.iter().map(String::as_str).collect()
}

/// The span notation, `L<start>-L<end>`, is what the report fields and renderers show.
fn blast_node(node: Node) -> BlastNode {
    BlastNode {
        span: format!("L{}-L{}", node.start_line, node.end_line),
        id: node.id,
        name: node.name,
        kind: node.kind.as_str().to_owned(),
        path: node.file_path,
    }
}
