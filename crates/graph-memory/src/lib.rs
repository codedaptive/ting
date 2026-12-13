//! A single, initially empty graph for callers that need no persistent index.

mod counts;
mod edges;
mod files;
mod nodes;
mod writes;

use shared_model::{Edge, FileRecord, Node};
use std::cell::RefCell;
use std::collections::BTreeMap;

/// A small graph. Each instance owns its rows and assigns positive catalog and edge ids.
#[derive(Default)]
pub struct MemoryGraph(RefCell<Rows>);

#[derive(Default)]
struct Rows {
    nodes: Vec<(i64, Node)>,
    edges: Vec<(i64, Edge)>,
    files: BTreeMap<String, FileRecord>,
    pending: Vec<String>,
}

type Result<T> = std::result::Result<T, graph_api::GraphError>;
