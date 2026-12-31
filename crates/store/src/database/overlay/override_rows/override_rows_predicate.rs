use persistence_kit::{Column, StoragePredicate};

use super::OverrideRows;

impl OverrideRows {
    pub(super) fn predicate(&self, table: &str) -> StoragePredicate {
        StoragePredicate::And(self.key.iter().map(|(name, value)| {
            StoragePredicate::Eq(Column::new(table, name.as_str()), value.clone())
        }).collect())
    }
}
