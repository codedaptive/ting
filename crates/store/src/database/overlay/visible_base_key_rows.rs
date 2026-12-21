use std::sync::atomic::AtomicBool;
use std::collections::{HashMap, HashSet};

use ::shared::{ReferenceKind, UnresolvedReference};

use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;
use crate::database::keys::ReferenceKey;
use crate::database::query::text_in_chunks::IN_CHUNK;
use crate::database::writes::StopOutcome;

pub(in crate::database) fn visible_base_key_rows(
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    keys: &HashSet<ReferenceKey>,
    stop: Option<&AtomicBool>,
) -> Result<StopOutcome<Vec<UnresolvedReference>>, StoreError> {
    let mut by_kind: HashMap<ReferenceKind, HashSet<&str>> = HashMap::new();
    for key in keys {
        by_kind.entry(key.reference_kind).or_default().insert(&key.from_node_id);
    }
    let mut found = Vec::with_capacity(keys.len());
    for (kind, nodes) in by_kind {
        let ids: Vec<_> = nodes.into_iter().collect();
        for chunk in ids.chunks(IN_CHUNK) {
            if shared::stop_requested(stop) {
                return Ok(StopOutcome { value: found, stopped: true });
            }
            for row in base.references_from_nodes_base(chunk, &[kind])? {
                let key = ReferenceKey::from(&row);
                if keys.contains(&key) && !shadow.hides_reference_key(&key) {
                    found.push(row);
                }
            }
        }
    }
    Ok(StopOutcome { value: found, stopped: false })
}
