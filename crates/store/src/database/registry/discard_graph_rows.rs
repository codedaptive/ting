use persistence_kit::RowStore;

use super::drop_unpublished_rows::drop_unpublished_rows;
use super::id_eq::id_eq;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::row::read::integer;
use crate::StoreError;

pub(super) fn discard_graph_rows(
    rows: &dyn RowStore,
    graph_id: i64,
    own_job: Option<i64>,
) -> Result<(), StoreError> {
    let holder = |table: &str, predicate| -> Result<Option<i64>, StoreError> {
        Ok(query_mapped(rows, table, Some(&predicate), &[], None, |row| {
            integer(row, "job_id")
        })?
        .into_iter()
        .find(|&id| Some(id) != own_job))
    };
    let holds = "registry_job_graphs";
    let held_by = holder(holds, id_eq(holds, "graph_id", graph_id))?;
    let identity = drop_unpublished_rows(rows, graph_id)?;
    if let Some(job_id) = held_by {
        return Err(StoreError::HeldByJob { graph_id, job_id });
    }
    if let Some(identity) = identity {
        let needs = "registry_job_needs";
        if let Some(job_id) = holder(needs, text_eq(needs, "identity", &identity))? {
            return Err(StoreError::HeldByJob { graph_id, job_id });
        }
    }
    Ok(())
}
