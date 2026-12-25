use super::end_registry_job::end_registry_job;
use super::service_shared::ServiceShared;
use ::store::registry::RegistryStore;

pub(super) fn discard_graph(shared: &ServiceShared, graph_id: i64, job_id: i64) {
    if let Err(error) = shared.registry.discard_store(&RegistryStore::Graph(graph_id)) {
        shared.log(&format!("could not discard graph {graph_id}: {error}"));
    }
    end_registry_job(shared, job_id);
}
