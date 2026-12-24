use ::shared::Edge;

use super::belongs_to_base::belongs_to_base;
use super::decode::decode;
use super::layered_row_ids::LayeredRowIds;
use super::layered_store::LayeredStore;
use super::shadowed_reads::ShadowedReads;
use super::visible_base_edge_keys::visible_base_edge_keys;
use crate::database::base::store_error::StoreError;
use crate::database::keys::EdgeKey;

pub(in crate::database) fn layered_edge_by_id(
    layer: &LayeredStore,
    shadow: &ShadowedReads,
    id: i64,
) -> Result<Option<Edge>, StoreError> {
    if belongs_to_base(layer.depth, id) {
        return Ok(layer.base.edge_by_row_id(id)?
            .filter(|edge| !shadow.hides_edge(edge))
            .map(|edge| shadow.shown_edge(edge)));
    }
    let (depth, local) = decode(id);
    if depth != layer.depth {
        return Ok(None);
    }
    let Some(edge) = layer.overlay.edge_by_row_id(local)? else { return Ok(None) };
    let visible = visible_base_edge_keys(&*layer.base, shadow, [edge.source.as_str()])?;
    Ok((!visible.contains_key(&EdgeKey::from(&edge))).then_some(edge))
}
