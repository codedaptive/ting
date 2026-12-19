use std::collections::HashSet;

use persistence_kit::{RowStore, TypedValue};
use serde_json::Value;

use super::synthesized_edges::synthesized_edges;
use super::SynthTouchCache;
use crate::database::base::store_error::StoreError;

pub(super) fn read_synth_touch_cache(rows: &dyn RowStore) -> Result<SynthTouchCache, StoreError> {
    let mut endpoints = HashSet::new();
    let mut registered_sites = Vec::new();
    for mut edge in synthesized_edges(rows, &["source", "target", "metadata"])? {
        for column in ["source", "target"] {
            if let Some(TypedValue::Text(id)) = edge.values.remove(column) {
                endpoints.insert(id);
            }
        }
        if let Some(TypedValue::Text(metadata)) = edge.get("metadata") {
            registered_sites.extend(registered_at(metadata));
        }
    }
    registered_sites.sort_unstable();
    registered_sites.dedup();
    Ok(SynthTouchCache { endpoints, registered_sites })
}

fn registered_at(metadata: &str) -> Option<String> {
    match serde_json::from_str::<Value>(metadata).ok()?.get("registeredAt")? {
        Value::String(site) => Some(site.clone()),
        _ => None,
    }
}
