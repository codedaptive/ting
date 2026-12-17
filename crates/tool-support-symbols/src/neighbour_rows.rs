//! Collected callers/callees and their list annotations (src/mcp/tools.ts, fork 4fdda779).

use ::shared_model::{Edge, Node};
use std::collections::{HashMap, HashSet};

/// One definition group's neighbours in first-appearance order, with first-row labels and recursion, and for
/// callers every call-site edge by caller id (`sites`, merged across the group's definitions; the source of
/// `locations` and of `callers_completeness`'s `name-only` count); `sites` is empty for callees.
#[derive(Default)]
pub(crate) struct NeighbourRows {
    pub nodes: Vec<Node>,
    pub labels: HashMap<String, String>,
    pub locations: HashMap<String, String>,
    pub recursive: HashSet<String>,
    pub sites: HashMap<String, Vec<Edge>>,
}
