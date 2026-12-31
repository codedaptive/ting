use std::collections::BTreeMap;

use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};

use super::super::insert_or_ignore::insert_or_ignore;
use super::OverrideRows;
use crate::StoreError;

const SYNTHESIZED: &str = "synthesized";

impl OverrideRows {
    pub(super) fn synthesis_is(&self, claimed: bool) -> StoragePredicate {
        StoragePredicate::And(vec![
            self.predicate(self.table),
            StoragePredicate::Eq(Column::new(self.table, SYNTHESIZED), TypedValue::Int(i64::from(claimed))),
        ])
    }

    pub(super) fn hidden_by_synthesis(&self, rows: &dyn RowStore) -> Result<bool, StoreError> {
        Ok(self.takes_synthesis
            && rows.count(self.table, Some(&self.synthesis_is(true))).map_err(StoreError::Kit)? != 0)
    }

    pub(in crate::database::overlay) fn hide_by_synthesis(&self, rows: &dyn RowStore) -> Result<(), StoreError> {
        let mut values = self.key.clone();
        values.insert(SYNTHESIZED.into(), TypedValue::Int(1));
        if !insert_or_ignore(rows, self.table, values)? {
            let values = BTreeMap::from([(SYNTHESIZED.into(), TypedValue::Int(1))]);
            rows.update(self.table, values, &self.synthesis_is(false)).map_err(StoreError::Kit)?;
        }
        Ok(())
    }
}
