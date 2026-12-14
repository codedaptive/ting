//! `CallerRows`: one definition's callers, or the union of every definition's, as a callers JSON answer lists them.

use std::collections::HashSet;

use shared_model::{Edge, Node};

/// A definition group (empty for the union) with its call-site rows merged as the CLI merges callers: `nodes` in
/// the order first met, `edges` once per site, and the ids of callers that are the definition itself (`recursive`).
#[derive(Debug, Default)]
pub(crate) struct CallerRows {
    /// The definition's overloads; the first heads it.
    pub(crate) group: Vec<Node>,
    /// The callers, each once by id at the place first met, holding the last copy merged.
    pub(crate) nodes: Vec<Node>,
    /// The call-site edges, each once by (source, target, kind, line, column), holding the last copy merged.
    pub(crate) edges: Vec<Edge>,
    /// The ids of callers marked recursive by any row merged.
    pub(crate) recursive: HashSet<String>,
}
