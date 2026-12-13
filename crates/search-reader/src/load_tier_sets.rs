//! `load_tier_sets`: which ids each tier may answer for.

use std::collections::HashSet;

use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};

use search_sidecar::row_int;
use search_sidecar::row_text;
use search_sidecar::DocTier;

/// `(delta_live, retired)` from `search_docs` (`ReaderView` says how they are used): every row not in the base
/// tier, read through the tier index, so the cost follows what syncs changed, not the corpus.
pub(super) fn load_tier_sets(
    rows: &dyn RowStore,
) -> Result<(HashSet<String>, HashSet<String>), String> {
    let not_base = StoragePredicate::Neq(
        Column::new("search_docs", "tier"),
        TypedValue::Int(DocTier::Base as i64),
    );
    let found = rows
        .query_projected(
            "search_docs",
            &["node_id", "tier"],
            Some(&not_base),
            &[],
            None,
            None,
        )
        .map_err(|err| format!("search sidecar: reading search_docs: {err}"))?;
    let mut delta_live = HashSet::new();
    let mut retired = HashSet::with_capacity(found.len());
    for row in found {
        let id = row_text(&row, "search_docs", "node_id")?;
        if row_int(&row, "search_docs", "tier")? == DocTier::Delta as i64 {
            delta_live.insert(id.clone());
        }
        retired.insert(id);
    }
    Ok((delta_live, retired))
}
