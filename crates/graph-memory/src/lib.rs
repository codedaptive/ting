//! An initially empty graph for callers that need no persistent index.

mod counts;
mod edges;
mod files;
mod layer;
mod nodes;
mod parking;
mod references;
mod statistics;
mod status;
mod sync;
mod resolve;
mod writes;

use graph_data::LayerId;
use shared_model::{Edge, FileRecord, Node, UnresolvedReference};
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// An independent graph with positive catalog, reference and edge ids.
pub struct MemoryGraph {
    id: LayerId,
    base: Option<(std::sync::Arc<MemoryGraph>, u64)>,
    rows: Mutex<Rows>,
    resolution_capacity: usize,
}

#[derive(Default)]
struct Rows {
    nodes: Vec<(i64, Node)>,
    edges: Vec<(i64, Edge)>,
    files: BTreeMap<String, FileRecord>,
    references: Vec<Reference>,
    metadata: BTreeMap<String, (String, i64)>,
    inputs: std::collections::BTreeSet<String>,
    checkpoint: u64,
    revision: u64,
    content: u64,
}

struct Reference {
    value: UnresolvedReference,
    parked: Option<String>,
}

impl MemoryGraph {
    fn rows(&self) -> MutexGuard<'_, Rows> {
        self.rows.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn commit<T>(&self, write: impl FnOnce(&mut Rows) -> T) -> Result<T> {
        let mut rows = self.rows();
        rows.revision += 1;
        Ok(write(&mut rows))
    }
}

type Result<T> = std::result::Result<T, graph_data::GraphError>;

mod in_memory_graph;
mod in_memory_graph_new;
mod in_memory_graph_reader;
mod rows;
mod sql_order;
pub use in_memory_graph::InMemoryGraph;
