use std::collections::{HashMap, HashSet};

use super::hidden_region::HiddenRegion;
use super::hidden_totals::HiddenTotals;
use super::overlay_base::OverlayBase;
use crate::database::keys::ReferenceKey;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::row::unresolved_reference_from_row;
use crate::{Store, StoreError};

pub(super) fn delta_pending(
    overlay: &Store,
    base: &dyn OverlayBase,
    region: &HiddenRegion,
    content: &HashMap<String, [bool; 2]>,
    totals: &mut [HiddenTotals; 2],
) -> Result<(), StoreError> {
    let sources: HashSet<_> = content.iter().filter(|(_, state)| state[0] != state[1])
        .map(|(id, _)| id.as_str()).chain(region.reference_keys.keys().map(|key| key.from_node_id.as_str())).collect();
    if sources.is_empty() || base.counts()?.pending_references == 0 {
        return Ok(());
    }
    let mut live = HashSet::new();
    let sources: Vec<_> = sources.into_iter().collect();
    for predicate in text_in_chunks("reference_overrides", "from_node_id", &sources) {
        let references = query_mapped(overlay.rows().as_ref(), "reference_overrides", Some(&predicate), &[], None, unresolved_reference_from_row)?;
        live.extend(references.iter().map(ReferenceKey::from));
    }
    let mut before = live.clone();
    for (key, overridden) in &region.reference_keys {
        if *overridden {
            before.insert(key.clone());
        } else {
            before.remove(key);
        }
    }
    for (i, keys) in [before, live].iter().enumerate() {
        let hidden = sources.iter().copied().filter(|id| content.get(*id).is_some_and(|state| state[i])).map(str::to_owned).collect();
        totals[i].pending = base.pending_count_hidden(&hidden, keys)?.try_into().unwrap_or(i64::MAX);
    }
    Ok(())
}
