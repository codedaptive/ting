use super::service_shared::ServiceShared;

pub(super) fn end_registry_job(shared: &ServiceShared, job_id: i64) {
    if let Err(error) = shared.registry.end_job(job_id) {
        shared.log(&format!("could not end job {job_id} in the registry: {error}"));
    }
}
