use super::service_shared::ServiceShared;
use ::store::registry::Registry;

pub(super) fn end_registry_job(shared: &ServiceShared, handle: &Registry, job_id: i64) {
    if let Err(error) = handle.end_job(job_id) {
        shared.log(&format!("could not end job {job_id} in the registry: {error}"));
    }
}
