use std::collections::{BTreeSet, HashMap};

use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;
use crate::database::keys::EdgeKey;

pub(in crate::database) fn visible_base_edge_keys<'a>(
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    sources: impl IntoIterator<Item = &'a str>,
) -> Result<HashMap<EdgeKey, EdgeKey>, StoreError> {
    let sources: Vec<&str> = sources.into_iter().collect::<BTreeSet<_>>().into_iter().collect();
    if sources.is_empty() {
        return Ok(HashMap::new());
    }
    Ok(base
        .edges_out_of(&sources, &[])?
        .into_iter()
        .filter(|edge| !shadow.hides_edge(edge))
        .map(|edge| {
            let below = EdgeKey::from(&edge);
            (EdgeKey::from(&shadow.shown_edge(edge)), below)
        })
        .collect())
}
