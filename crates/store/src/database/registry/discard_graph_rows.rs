use persistence_kit::RowStore;

use super::drop_unpublished_rows::drop_unpublished_rows;
use super::first_other_job::first_other_job;
use super::graph_holder::graph_holder;
use crate::database::query::text_eq::text_eq;
use crate::StoreError;

pub(super) fn discard_graph_rows(
    rows: &dyn RowStore,
    graph_id: i64,
    own_job: Option<i64>,
) -> Result<(), StoreError> {
    let held_by = graph_holder(rows, graph_id, own_job)?;
    let identity = drop_unpublished_rows(rows, graph_id)?;
    if let Some(job_id) = held_by {
        return Err(StoreError::HeldByJob { graph_id, job_id });
    }
    if let Some(identity) = identity {
        let needs = "registry_job_needs";
        if let Some(job_id) =
            first_other_job(rows, needs, text_eq(needs, "identity", &identity), own_job)?
        {
            return Err(StoreError::HeldByJob { graph_id, job_id });
        }
    }
    Ok(())
}
