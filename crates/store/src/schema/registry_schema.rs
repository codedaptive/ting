use persistence_kit::SchemaDeclaration;

use super::registry_graphs_table::registry_graphs_table;
use super::registry_graph_branches_table::registry_graph_branches_table;
use super::registry_graph_search_files_table::registry_graph_search_files_table;
use super::registry_branch_newest_table::registry_branch_newest_table;
use super::registry_own_layers_table::registry_own_layers_table;
use super::registry_own_generations_table::registry_own_generations_table;
use super::registry_generation_pins_table::registry_generation_pins_table;
use super::registry_jobs_table::registry_jobs_table;
use super::registry_job_needs_table::registry_job_needs_table;
use super::registry_job_graphs_table::registry_job_graphs_table;
use super::registry_counters_table::registry_counters_table;
use super::registry_rebuilds_table::registry_rebuilds_table;
use super::registry_leases_table::registry_leases_table;
use super::{REGISTRY_KIT_ID, REGISTRY_SCHEMA_VERSION};

pub(crate) fn registry_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        REGISTRY_KIT_ID,
        REGISTRY_SCHEMA_VERSION,
        vec![
            registry_graphs_table(),
            registry_graph_branches_table(),
            registry_graph_search_files_table(),
            registry_branch_newest_table(),
            registry_own_layers_table(),
            registry_own_generations_table(),
            registry_generation_pins_table(),
            registry_jobs_table(),
            registry_job_needs_table(),
            registry_job_graphs_table(),
            registry_counters_table(),
            registry_rebuilds_table(),
            registry_leases_table(),
        ],
    )
}
