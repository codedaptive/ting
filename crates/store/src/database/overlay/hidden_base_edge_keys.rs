use super::shadowed_reads::ShadowedReads;
use crate::database::keys::EdgeKey;

pub(super) fn hidden_base_edge_keys(shadow: &ShadowedReads, key: &EdgeKey) -> Vec<EdgeKey> {
    let paired = shadow.base_by_layer.get(&key.target);
    let unpaired = (!shadow.layer_by_base.contains_key(&key.target)).then_some(&key.target);
    paired
        .into_iter()
        .chain(unpaired)
        .map(|target| EdgeKey { target: target.clone(), ..key.clone() })
        .filter(|below| shadow.edge_overrides.contains(below))
        .collect()
}
