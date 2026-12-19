use super::{insert_supertype_edge::insert_supertype_edge, ColdContext};
use ::shared::Edge;
use std::sync::{atomic::Ordering, PoisonError};
impl ColdContext {
    pub fn record_supertype_batch(
        &self,
        new_edges: &[Edge],
        resolved_supertype_refs: &[(&str, i64)],
    ) {
        let mut changed = false;
        {
            let mut edges_map = self
                .supertype_edges
                .write()
                .unwrap_or_else(PoisonError::into_inner);
            for edge in new_edges {
                changed |= insert_supertype_edge(&mut edges_map, edge);
            }
        }
        {
            let mut refs_map = self
                .unresolved_supertype_refs
                .write()
                .unwrap_or_else(PoisonError::into_inner);
            for &(from_node_id, row_id) in resolved_supertype_refs {
                if let Some(list) = refs_map.get_mut(from_node_id) {
                    let before = list.len();
                    list.retain(|(id, _)| *id != row_id);
                    if list.len() != before {
                        changed = true;
                    }
                }
            }
        }
        if changed {
            self.supertype_generation.fetch_add(1, Ordering::AcqRel);
        }
    }
}
