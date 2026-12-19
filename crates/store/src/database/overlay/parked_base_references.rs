use std::collections::{HashMap, HashSet};

use ::shared::UnresolvedReference;

use super::every_reference_kind::every_reference_kind;
use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;

const PAGE: usize = 1000;

pub(in crate::database) fn parked_base_references(
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
) -> Result<Vec<UnresolvedReference>, StoreError> {
    let mut pending = HashSet::new();
    let mut after = 0;
    loop {
        let page = base.pending_references_after(after, PAGE, None)?;
        let Some(last) = page.last().and_then(|reference| reference.row_id) else { break };
        after = last;
        pending.extend(page.into_iter().filter_map(|reference| reference.row_id));
    }
    let kinds = every_reference_kind();
    let mut parked = Vec::new();
    let mut after = 0;
    loop {
        let page = base.node_catalog_after(after, PAGE)?;
        let Some(last) = page.last() else { break };
        after = last.row_id;
        let ids: Vec<_> = page.iter().map(|node| node.id.as_str()).collect();
        let mut by_node = HashMap::new();
        for row in base.references_from_nodes_base(&ids, &kinds)? {
            if shadow.hides_reference(&row) || row.row_id.is_some_and(|id| pending.contains(&id)) {
                continue;
            }
            by_node.entry(row.from_node_id.clone()).or_insert_with(Vec::new).push(row);
        }
        for id in ids {
            if let Some(rows) = by_node.remove(id) {
                parked.extend(rows);
            }
        }
    }
    Ok(parked)
}
