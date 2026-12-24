use persistence_kit::SchemaDeclaration;

use super::edge_override_causes_table::edge_override_causes_table;
use super::edge_overrides_table::edge_overrides_table;
use super::edges_table::edges_table;
use super::files_table::files_table;
use super::fresh_store_ddl::fresh_store_ddl;
use super::graph_identity_table::graph_identity_table;
use super::hidden_totals_table::hidden_totals_table;
use super::layer_held_paths_table::layer_held_paths_table;
use super::layer_node_pairs_table::layer_node_pairs_table;
use super::layer_search_totals_table::layer_search_totals_table;
use super::layers_below_table::layers_below_table;
use super::name_segment_vocab_table::name_segment_vocab_table;
use super::nodes_table::nodes_table;
use super::own_generation_table::own_generation_table;
use super::path_tombstones_table::path_tombstones_table;
use super::project_metadata_table::project_metadata_table;
use super::reference_override_causes_table::reference_override_causes_table;
use super::reference_overrides_table::reference_overrides_table;
use super::search_lengths_table::search_lengths_table;
use super::search_terms_table::search_terms_table;
use super::store_indices::store_indices;
use super::store_kit_id::STORE_KIT_ID;
use super::store_schema_version::STORE_SCHEMA_VERSION;
use super::unresolved_refs_table::unresolved_refs_table;

pub fn store_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        STORE_KIT_ID,
        STORE_SCHEMA_VERSION,
        vec![
            nodes_table(),
            edges_table(),
            files_table(),
            unresolved_refs_table(),
            project_metadata_table(),
            search_lengths_table(),
            search_terms_table(),
            path_tombstones_table(),
            edge_overrides_table(),
            reference_overrides_table(),
            name_segment_vocab_table(),
            hidden_totals_table(),
            layer_held_paths_table(),
            layer_node_pairs_table(),
            layers_below_table(),
            edge_override_causes_table(),
            reference_override_causes_table(),
            layer_search_totals_table(),
            graph_identity_table(),
            own_generation_table(),
        ],
    )
    .with_indices(store_indices())
    .with_migrations(vec![fresh_store_ddl()])
}
