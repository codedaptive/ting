//! `Store::search_totals`: this layer's BM25 collection totals, net of shadowed files.

use std::collections::HashSet;

use persistence_kit::StoragePredicate;

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::StatsReads;
use crate::database::query::projected::projected;
use crate::database::search_counts::search_totals::SearchTotals;
use crate::row::RowError;
use crate::row::SqlValue;

impl Store {
    pub fn search_totals(&self, shadowed: &[&str]) -> Result<SearchTotals, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return StatsReads::search_totals(layer, shadowed);
        }
        self.require_search_counts()?;
        let shadowed: HashSet<&str> = shadowed.iter().copied().collect();
        let mut totals = SearchTotals::default();
        let rows = self.rows();
        let columns = ["file_path", "length"];
        for row in projected(rows.as_ref(), "search_lengths", &columns, &StoragePredicate::IsTrue)? {
            let length = length_of(row.get("length"))?;
            if matches!(row.get("file_path"), Some(SqlValue::Text(path)) if shadowed.contains(path.as_str())) {
                continue;
            }
            totals.documents += 1;
            totals.tokens += length;
        }
        Ok(totals)
    }
}

fn length_of(value: Option<&SqlValue>) -> Result<u64, StoreError> {
    match value {
        Some(SqlValue::Integer(length)) if *length >= 0 => Ok(length.unsigned_abs()),
        found => Err(StoreError::Row(RowError::WrongType {
            column: "length",
            expected: "integer",
            found: found.cloned().unwrap_or(SqlValue::Null),
        })),
    }
}
