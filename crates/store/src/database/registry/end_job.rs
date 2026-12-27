use super::id_eq::id_eq;
use super::Registry;
use crate::StoreError;

impl Registry {
    pub fn end_job(&self, job_id: i64) -> Result<(), StoreError> {
        self.transaction(|rows| {
            let remove = |table| rows.delete(table, &id_eq(table, "job_id", job_id)).map_err(StoreError::Kit);
            if remove("registry_jobs")? == 0 {
                return Err(StoreError::NotInRegistry { what: format!("job {job_id}") });
            }
            remove("registry_job_needs")?;
            remove("registry_job_graphs")?;
            Ok(())
        })
    }
}
