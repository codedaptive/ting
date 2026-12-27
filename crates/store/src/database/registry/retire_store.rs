use persistence_kit::{Column, OrderClause, RowStore};

use super::keeper::keeper;
use super::rebuild_grace::rebuild_grace;
use super::{Registry, RegistryStore, RetireOutcome};
use crate::database::query::query_mapped::query_mapped;
use crate::row::read::integer;
use crate::StoreError;

impl Registry {
    pub fn retire_store(&self, store: &RegistryStore, now: i64, grace: i64) -> Result<RetireOutcome, StoreError> {
        self.retire_checked(store, |rows| match rebuild_grace(rebuilt_at(rows)?, now, grace) {
            Some(until) => Ok(Some(RetireOutcome::RebuildGrace { until })),
            None => keeper(rows, store),
        })
    }
}

fn rebuilt_at(rows: &dyn RowStore) -> Result<Option<i64>, StoreError> {
    let table = "registry_rebuilds";
    let order = [OrderClause::descending(Column::new(table, "rebuilt_at"))];
    Ok(query_mapped(rows, table, None, &order, Some(1), |row| integer::<i64, _>(row, "rebuilt_at"))?.pop())
}
