//! `Store::fill_search_counts`: build every node's BM25 counts from scratch, in one write transaction.

use persistence_kit::{RowStore, StoragePredicate};

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::query_mapped::query_mapped;
use crate::database::search_counts::clear_search_counts_pending::clear_search_counts_pending;
use crate::database::search_counts::write_node_search_counts::write_node_search_counts;
use crate::row::node_from_row;

impl Store {
    pub fn fill_search_counts(&self) -> Result<(), StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.fill_search_counts();
        }
        self.require_writer()?;
        self.write_transaction(fill)
    }
}

/// The transaction's work on `rows`.
fn fill(rows: &dyn RowStore) -> Result<(), StoreError> {
    for table in ["search_lengths", "search_terms"] {
        rows.delete(table, &StoragePredicate::IsTrue)
            .map_err(StoreError::Kit)?;
    }
    for node in query_mapped(rows, "nodes", None, &[], None, node_from_row)? {
        write_node_search_counts(rows, &node)?;
    }
    clear_search_counts_pending(rows)
}
