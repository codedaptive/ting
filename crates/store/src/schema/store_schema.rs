use persistence_kit::{ColumnDeclaration, Migration, SchemaDeclaration, SchemaOperation};

use super::edge_overrides_table::edge_overrides_table;
use super::edges_table::edges_table;
use super::files_table::files_table;
use super::hidden_totals_table::hidden_totals_table;
use super::index_layout_migration::index_layout_migration;
use super::name_segment_vocab_table::name_segment_vocab_table;
use super::node_row_id_migration::node_row_id_migration;
use super::nodes_table::nodes_table;
use super::overlay_migration::overlay_migration;
use super::path_tombstones_table::path_tombstones_table;
use super::project_metadata_table::project_metadata_table;
use super::reference_copy_ordinal_migration::reference_copy_ordinal_migration;
use super::reference_overrides_table::reference_overrides_table;
use super::search_counts_migration::search_counts_migration;
use super::search_lengths_table::search_lengths_table;
use super::search_terms_file_index_migration::search_terms_file_index_migration;
use super::search_terms_table::search_terms_table;
use super::segment_vocab_migration::segment_vocab_migration;
use super::store_indices::store_indices;
use super::store_kit_id::STORE_KIT_ID;
use super::store_schema_version::STORE_SCHEMA_VERSION;
use super::synthesis_inputs_migration::synthesis_inputs_migration;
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
        ],
    )
    .with_indices(store_indices())
    .with_migrations(vec![
        synthesis_inputs_migration(),
        search_counts_migration(),
        overlay_migration(),
        segment_vocab_migration(),
        search_terms_file_index_migration(),
        node_row_id_migration(),
        index_layout_migration(),
        reference_copy_ordinal_migration(),
        Migration {
            from_version: 9,
            to_version: 11,
            operations: vec![SchemaOperation::AddColumn {
                table: "files".into(),
                column: ColumnDeclaration::text("test_level").nullable(),
            }],
        },
        Migration {
            from_version: 11,
            to_version: 12,
            operations: vec![SchemaOperation::CreateTable(hidden_totals_table())],
        },
    ])
}
