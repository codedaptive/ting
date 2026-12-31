use std::collections::{BTreeSet, HashSet};

use super::LayerHeld;
use ::resolve_base::context::ResolutionContext;

impl LayerHeld {
    pub(crate) fn new(ctx: &dyn ResolutionContext, paths: &BTreeSet<String>) -> Self {
        let mut seen = HashSet::new();
        let nodes = paths
            .iter()
            .flat_map(|path| ctx.get_nodes_in_file(path))
            .filter(|node| seen.insert(node.id.clone()))
            .collect();
        Self { paths: paths.clone(), nodes }
    }
}
