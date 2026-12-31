use super::end_registry_job::end_registry_job;
use super::service_shared::ServiceShared;
use ::store::registry::{Registry, RegistryStore, RetireOutcome};

pub(super) fn discard_graph(shared: &ServiceShared, handle: &Registry, graph_id: i64, job_id: i64) {
    end_registry_job(shared, handle, job_id);
    match handle.discard_store(&RegistryStore::Graph(graph_id)) {
        Ok(RetireOutcome::Retired) => {}
        Ok(kept) => shared.log(&format!("kept graph {graph_id} of job {job_id}: {kept:?}")),
        Err(error) => shared.log(&format!("could not discard graph {graph_id}: {error}")),
    }
}
