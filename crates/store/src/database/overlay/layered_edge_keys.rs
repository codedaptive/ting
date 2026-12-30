use super::belongs_to_base::belongs_to_base;
use super::layered_edge_by_id::layered_edge_by_id;
use super::layered_store::LayeredStore;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;
use crate::database::keys::{EdgeKey, HideCauses};

pub(in crate::database) fn layered_edge_keys(
    layer: &LayeredStore,
    shadow: &ShadowedReads,
    ids: &[i64],
    causes: &HideCauses<i64>,
) -> Result<(Vec<EdgeKey>, HideCauses<EdgeKey>), StoreError> {
    let mut keys = Vec::new();
    let mut key_causes = HideCauses::new();
    for &id in ids {
        let (key, shown) = match layered_edge_by_id(layer, shadow, id)? {
            Some(edge) => (EdgeKey::from(&edge), true),
            None => match overridden_base_edge_key(layer, shadow, id)? {
                Some(key) => (key, false),
                None => continue,
            },
        };
        if let Some(id_causes) = causes.get(&id) {
            key_causes.entry(key.clone()).or_default().extend(id_causes.iter().cloned());
        }
        if shown {
            keys.push(key);
        }
    }
    Ok((keys, key_causes))
}

fn overridden_base_edge_key(
    layer: &LayeredStore,
    shadow: &ShadowedReads,
    id: i64,
) -> Result<Option<EdgeKey>, StoreError> {
    if !belongs_to_base(layer.depth, id) {
        return Ok(None);
    }
    Ok(layer
        .base
        .edge_by_row_id(id)?
        .filter(|edge| shadow.edge_overrides.contains(&EdgeKey::from(edge)))
        .map(|edge| EdgeKey::from(&shadow.shown_edge(edge))))
}
