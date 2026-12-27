use super::id_eq::id_eq;
use super::Registry;
use crate::database::query::query_mapped::query_mapped;
use crate::row::read::integer;
use crate::StoreError;

impl Registry {
    pub fn end_stale_jobs(&self, keep: &[i64]) -> Result<usize, StoreError> {
        self.transaction(|rows| {
            let jobs = query_mapped(rows, "registry_jobs", None, &[], None, |row| {
                integer(row, "job_id")
            })?;
            let mut ended = 0;
            for job_id in jobs {
                if keep.contains(&job_id) {
                    continue;
                }
                for table in ["registry_jobs", "registry_job_needs", "registry_job_graphs"] {
                    rows.delete(table, &id_eq(table, "job_id", job_id))
                        .map_err(StoreError::Kit)?;
                }
                ended += 1;
            }
            Ok(ended)
        })
    }
}
