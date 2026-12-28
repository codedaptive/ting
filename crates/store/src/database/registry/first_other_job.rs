use persistence_kit::{RowStore, StoragePredicate};

use crate::database::query::query_mapped::query_mapped;
use crate::row::read::integer;
use crate::StoreError;

pub(super) fn first_other_job(
    rows: &dyn RowStore,
    table: &str,
    predicate: StoragePredicate,
    except: Option<i64>,
) -> Result<Option<i64>, StoreError> {
    Ok(query_mapped(rows, table, Some(&predicate), &[], None, |row| {
        integer(row, "job_id")
    })?
    .into_iter()
    .find(|&id| Some(id) != except))
}
