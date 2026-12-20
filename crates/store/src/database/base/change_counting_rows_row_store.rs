//! `RowStore for ChangeCountingRows`: each call goes to the inner rows; writes note a content change.

use std::collections::BTreeMap;

use persistence_kit::{
    OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue,
};

use crate::database::base::change_counting_rows::ChangeCountingRows;
use crate::database::base::is_content_table::is_content_table;
use crate::database::base::update_changes_content::update_changes_content;
use crate::database::base::upsert_changes_content::upsert_changes_content;

/// Every row method, including those the Kit gives defaults for, calls the inner rows' own, so the SQLite store's
/// versions of them run. The three `*_as_of` reads keep the Kit's defaults: their `AsOfCoordinate` parameter comes
/// from `substrate-types`, which the store does not depend on, and those defaults call `query`, `query_projected`
/// and `query_skip_corrupt` here, which go to the inner rows. This impl has no row-level transaction methods of its
/// own (a Kit may have none, or give them no-op defaults): the store's writes run inside `Storage::transaction`
/// (`in_transaction`), never a transaction opened through these rows. A write is noted (`ChangeCountingRows::note`)
/// only after the inner write succeeded.
impl RowStore for ChangeCountingRows<'_> {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        let handle = self.inner.insert(table, values)?;
        self.note(is_content_table(table));
        Ok(handle)
    }

    fn upsert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        let change = upsert_changes_content(self.inner, self.base, table, &values)?;
        let handle = self.inner.upsert(table, values, conflict_columns)?;
        self.note(change);
        Ok(handle)
    }

    fn update(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        predicate: &StoragePredicate,
    ) -> StorageResult<usize> {
        let change = update_changes_content(table, &values);
        let affected = self.inner.update(table, values, predicate)?;
        self.note(change && affected > 0);
        Ok(affected)
    }

    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        let affected = self.inner.delete(table, predicate)?;
        self.note(is_content_table(table) && affected > 0);
        Ok(affected)
    }

    fn insert_sync(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        let handle = self.inner.insert_sync(table, values)?;
        self.note(is_content_table(table));
        Ok(handle)
    }

    fn upsert_sync(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        let change = upsert_changes_content(self.inner, self.base, table, &values)?;
        let handle = self.inner.upsert_sync(table, values, conflict_columns)?;
        self.note(change);
        Ok(handle)
    }

    fn delete_sync(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        let affected = self.inner.delete_sync(table, predicate)?;
        self.note(is_content_table(table) && affected > 0);
        Ok(affected)
    }

    fn query(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.inner.query(table, predicate, order_by, limit, offset)
    }

    fn query_projected(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.inner.query_projected(table, columns, predicate, order_by, limit, offset)
    }

    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.inner.count(table, predicate)
    }

    fn query_skip_corrupt(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        self.inner.query_skip_corrupt(table, predicate, order_by, limit, offset)
    }

    fn query_projected_skip_corrupt(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        self.inner
            .query_projected_skip_corrupt(table, columns, predicate, order_by, limit, offset)
    }
}
