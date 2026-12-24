use std::collections::{BTreeMap, BTreeSet};

use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};

use super::insert_or_ignore::insert_or_ignore;
use super::override_cause_text::OverrideCauseText;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::layer_file::OverrideCause;
use crate::row::ABSENT_COORDINATE;
use crate::{EdgeKey, ReferenceKey, StoreError};

pub(super) struct OverrideRows {
    table: &'static str,
    causes: &'static str,
    key: BTreeMap<String, TypedValue>,
}

impl OverrideRows {
    pub(super) fn edge(key: &EdgeKey) -> Self {
        let coordinate = |value: Option<u32>| TypedValue::Int(value.map_or(ABSENT_COORDINATE, i64::from));
        Self {
            table: "edge_overrides",
            causes: "edge_override_causes",
            key: BTreeMap::from([
                ("source".into(), TypedValue::Text(key.source.clone())),
                ("target".into(), TypedValue::Text(key.target.clone())),
                ("kind".into(), TypedValue::Text(key.kind.as_str().into())),
                ("line".into(), coordinate(key.line)),
                ("col".into(), coordinate(key.col)),
            ]),
        }
    }

    pub(super) fn reference(key: &ReferenceKey) -> Self {
        Self {
            table: "reference_overrides",
            causes: "reference_override_causes",
            key: BTreeMap::from([
                ("from_node_id".into(), TypedValue::Text(key.from_node_id.clone())),
                ("reference_name".into(), TypedValue::Text(key.reference_name.clone())),
                ("reference_kind".into(), TypedValue::Text(key.reference_kind.as_str().into())),
                ("line".into(), TypedValue::Int(i64::from(key.line))),
                ("col".into(), TypedValue::Int(i64::from(key.col))),
            ]),
        }
    }

    fn predicate(&self, table: &str) -> StoragePredicate {
        StoragePredicate::And(self.key.iter().map(|(name, value)| {
            StoragePredicate::Eq(Column::new(table, name.as_str()), value.clone())
        }).collect())
    }

    pub(super) fn hide(self, rows: &dyn RowStore) -> Result<bool, StoreError> {
        insert_or_ignore(rows, self.table, self.key)
    }

    pub(super) fn hide_for(self, rows: &dyn RowStore, cause: &OverrideCause) -> Result<bool, StoreError> {
        self.add_cause(rows, TypedValue::Text(OverrideCauseText::encode(cause)))?;
        self.hide(rows)
    }

    pub(super) fn remove(&self, rows: &dyn RowStore) -> Result<u64, StoreError> {
        rows.delete(self.causes, &self.predicate(self.causes)).map_err(StoreError::Kit)?;
        self.remove_key(rows)
    }

    fn remove_key(&self, rows: &dyn RowStore) -> Result<u64, StoreError> {
        Ok(u64::from(rows.delete(self.table, &self.predicate(self.table)).map_err(StoreError::Kit)? != 0))
    }

    fn add_cause(&self, rows: &dyn RowStore, cause: TypedValue) -> Result<(), StoreError> {
        let mut values = self.key.clone();
        values.insert("cause".into(), cause);
        insert_or_ignore(rows, self.causes, values)?;
        Ok(())
    }

    pub(super) fn replace(self, rows: &dyn RowStore, causes: &BTreeSet<OverrideCause>) -> Result<(), StoreError> {
        if causes.is_empty() {
            self.remove(rows)?;
            return Ok(());
        }
        rows.delete(self.causes, &self.predicate(self.causes)).map_err(StoreError::Kit)?;
        for cause in causes {
            self.add_cause(rows, TypedValue::Text(OverrideCauseText::encode(cause)))?;
        }
        self.hide(rows)?;
        Ok(())
    }

    pub(super) fn retarget(&self, rows: &dyn RowStore, to: Self) -> Result<u64, StoreError> {
        if self.key == to.key || self.remove_key(rows)? == 0 {
            return Ok(0);
        }
        let predicate = self.predicate(self.causes);
        let causes = rows.query_projected(self.causes, &["cause"], Some(&predicate), &[], None, None)
            .map_err(StoreError::Kit)?;
        for row in causes {
            to.add_cause(rows, row.values["cause"].clone())?;
        }
        rows.delete(self.causes, &predicate).map_err(StoreError::Kit)?;
        to.hide(rows)?;
        Ok(1)
    }

    pub(super) fn drop_causes(rows: &dyn RowStore, removed: &[OverrideCause]) -> Result<u64, StoreError> {
        let encoded: Vec<_> = removed.iter().map(OverrideCauseText::encode).collect();
        let names: Vec<_> = encoded.iter().map(String::as_str).collect();
        let mut count = 0;
        for (table, causes) in [("edge_overrides", "edge_override_causes"),
                                ("reference_overrides", "reference_override_causes")] {
            for predicate in text_in_chunks(causes, "cause", &names) {
                let affected = rows.query(causes, Some(&predicate), &[], None, None).map_err(StoreError::Kit)?;
                rows.delete(causes, &predicate).map_err(StoreError::Kit)?;
                for mut row in affected {
                    row.values.remove("cause");
                    let entry = Self { table, causes, key: row.values };
                    if rows.count(causes, Some(&entry.predicate(causes))).map_err(StoreError::Kit)? == 0 {
                        count += entry.remove_key(rows)?;
                    }
                }
            }
        }
        Ok(count)
    }
}
