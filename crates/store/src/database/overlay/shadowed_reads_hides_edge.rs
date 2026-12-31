use ::shared::Edge;

use super::shadowed_reads::ShadowedReads;
use crate::database::keys::EdgeKey;

impl ShadowedReads {
    pub(in crate::database) fn hides_edge(&self, edge: &Edge) -> bool {
        self.hides_node(&edge.source)
            || self.edge_overrides.contains(&EdgeKey::from(edge))
    }
}
