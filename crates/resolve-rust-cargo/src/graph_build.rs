//! `GraphBuild`: the crate graph while `rust_crate_graph_of` reads it.

use std::collections::BTreeMap;

use crate::rust_crate_graph::RustCrateGraph;

/// The graph so far, with what reading it needs besides: each crate's manifest text, the first crate found for each
/// package name (with `-` as `_`), and the crates whose dependencies are still to read.
#[derive(Debug, Default)]
pub struct GraphBuild {
    pub graph: RustCrateGraph,
    pub manifests: BTreeMap<String, String>,
    pub by_name: BTreeMap<String, String>,
    pub queue: Vec<String>,
}
