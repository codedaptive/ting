use crate::{MemoryGraph, Result};
use graph_api::EdgeReads;
use shared_model::{Edge, EdgeKind};

impl MemoryGraph {
    fn incident(&self, ids: &[&str], kinds: &[EdgeKind], outgoing: bool, batch: bool) -> Result<Vec<Edge>> {
        let mut edges = self.edges_of_kind(kinds)?;
        edges.retain(|e| ids.contains(&endpoint(e, outgoing)));
        if batch {
            edges.sort_by(|a, b| {
                (endpoint(a, outgoing), a.kind.as_str()).cmp(&(endpoint(b, outgoing), b.kind.as_str()))
            });
        } else {
            edges.sort_by(|a, b| order(a, outgoing).cmp(&order(b, outgoing)));
        }
        Ok(edges)
    }
}

fn endpoint(e: &Edge, source: bool) -> &str {
    if source {
        &e.source
    } else {
        &e.target
    }
}

fn order(e: &Edge, outgoing: bool) -> (&str, &str, Option<u32>, Option<u32>) {
    (e.kind.as_str(), endpoint(e, !outgoing), e.line, e.column)
}

impl EdgeReads for MemoryGraph {
    fn edges_out(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>> {
        self.incident(&[id], kinds, true, false)
    }

    fn edges_in(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>> {
        self.incident(&[id], kinds, false, false)
    }

    fn edges_out_of(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>> {
        self.incident(ids, kinds, true, true)
    }

    fn edges_into(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>> {
        self.incident(ids, kinds, false, true)
    }

    fn edges_of_kind(&self, kinds: &[EdgeKind]) -> Result<Vec<Edge>> {
        Ok(self
            .0
            .borrow()
            .edges
            .iter()
            .filter(|(_, e)| kinds.is_empty() || kinds.contains(&e.kind))
            .map(|(_, e)| e.clone())
            .collect())
    }
}
