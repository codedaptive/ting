//! `Store::prefix_document_counts`: how many of this layer's nodes hold a token with each prefix.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::StatsReads;
use crate::database::query::projected::projected;
use crate::database::query::text_column::text_column;
use crate::database::search_counts::count_net_of_shadowed::count_net_of_shadowed;
use crate::database::search_counts::prefix_range::prefix_range;

impl Store {
    /// One entry per distinct prefix of `prefixes`: how many live nodes whose file is not in `shadowed` have at
    /// least one token starting with it (byte prefix, as `str::starts_with`); a node with several such tokens counts
    /// once, and an unmatched prefix maps to 0. The empty prefix counts the nodes with any token (`length > 0`).
    /// Each other prefix is one range read of `(node_id, file_path)` on `idx_search_terms_term`
    /// (`prefix_upper_bound`), counted distinct by node in memory with shadowed files left out. `StoreError::Unreadable`
    /// while the counts are not built (`require_search_counts`).
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`StatsReads
    /// for LayeredStore`).
    pub fn prefix_document_counts(
        &self,
        prefixes: &[&str],
        shadowed: &[&str],
    ) -> Result<BTreeMap<String, u64>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return StatsReads::prefix_document_counts(layer, prefixes, shadowed);
        }
        self.require_search_counts()?;
        let rows = self.rows();
        let hidden: HashSet<&str> = shadowed.iter().copied().collect();
        let mut counts = BTreeMap::new();
        for prefix in prefixes {
            if counts.contains_key(*prefix) {
                continue;
            }
            let count = if prefix.is_empty() {
                let any_token =
                    StoragePredicate::Gt(Column::new("search_lengths", "length"), TypedValue::Int(0));
                count_net_of_shadowed(rows.as_ref(), "search_lengths", &any_token, shadowed)?
            } else {
                visible_nodes_with_prefix(rows.as_ref(), prefix, &hidden)?
            };
            counts.insert(prefix.to_string(), count);
        }
        Ok(counts)
    }
}

fn visible_nodes_with_prefix(
    rows: &dyn RowStore,
    prefix: &str,
    hidden: &HashSet<&str>,
) -> Result<u64, StoreError> {
    let mut nodes = BTreeSet::new();
    let range = prefix_range("search_terms", "term", prefix);
    for row in projected(rows, "search_terms", &["node_id", "file_path"], &range)? {
        if !hidden.contains(text_column(&row, "file_path")?) {
            nodes.insert(text_column(&row, "node_id")?.to_string());
        }
    }
    Ok(u64::try_from(nodes.len()).unwrap_or(u64::MAX))
}
