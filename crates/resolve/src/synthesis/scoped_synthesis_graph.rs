use std::collections::HashSet;

use super::{LayerHeld, LayerReach, SynthesisGraph};
use ::shared::Node;

pub(crate) struct ScopedSynthesisGraph<'a> {
    pub(super) inner: &'a dyn SynthesisGraph,
    pub(super) nodes: Vec<Node>,
}

impl<'a> ScopedSynthesisGraph<'a> {
    pub(crate) fn new(inner: &'a dyn SynthesisGraph, held: &LayerHeld, reach: LayerReach) -> Self {
        let mut seen = HashSet::new();
        let mut nodes: Vec<_> = held.nodes.iter().cloned().chain(reach.nodes)
            .filter(|node| seen.insert(node.id.clone()))
            .collect();
        nodes.sort_unstable_by(|a, b| {
            (&a.file_path, a.start_line, &a.id).cmp(&(&b.file_path, b.start_line, &b.id))
        });
        Self { inner, nodes }
    }
}
