use std::path::Path;

use super::super::move_below::SourcedEdge;
use super::sourced_edges::sourced_edges;
use ::store::{EdgeKey, EdgeReads, OverlayBase, StoreError};

pub(super) fn edge_then(below_then: &dyn OverlayBase, tree: &Path, key: &EdgeKey) -> Result<SourcedEdge, StoreError> {
    let edges: Vec<_> = below_then
        .edges_out_of(&[key.source.as_str()], &[key.kind])?
        .into_iter()
        .filter(|edge| EdgeKey::from(edge) == *key)
        .collect();
    sourced_edges(below_then, edges)?.into_iter().next().ok_or_else(|| StoreError::Unreadable {
        path: tree.to_owned(),
        reason: format!("no edge below the moved parent for the override {} -> {}", key.source, key.target),
    })
}
