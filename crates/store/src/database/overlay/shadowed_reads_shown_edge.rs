use ::shared::Edge;

use super::shadowed_reads::ShadowedReads;

impl ShadowedReads {
    pub(super) fn shown_edge(&self, mut edge: Edge) -> Edge {
        if let Some(target) = self.layer_by_base.get(&edge.target) {
            edge.target.clone_from(target);
        }
        edge
    }
}
