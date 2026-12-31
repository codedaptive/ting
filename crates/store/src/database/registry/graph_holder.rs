use persistence_kit::RowStore;

use super::first_other_job::first_other_job;
use super::id_eq::id_eq;
use crate::StoreError;

pub(super) fn graph_holder(
    rows: &dyn RowStore,
    graph_id: i64,
    except: Option<i64>,
) -> Result<Option<i64>, StoreError> {
    let table = "registry_job_graphs";
    first_other_job(rows, table, id_eq(table, "graph_id", graph_id), except)
}
