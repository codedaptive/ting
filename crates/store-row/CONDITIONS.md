# Catalog and edge rows

The catalog record belongs to [graph-data](../graph-data/CONDITIONS.md). The row decoder reads its fields directly.

- catalog_node_from_row decodes every named field into the shared record in any column order → tests/catalog.rs::catalog_decodes_directly_into_graph_data
- catalog_node_from_row preserves the maximum signed row id → tests/catalog.rs::catalog_decodes_directly_into_graph_data
- catalog_node_from_row reports the name of any missing column → tests/catalog.rs::bad_catalog_columns_name_the_field
- catalog_node_from_row reports the name of a required column holding NULL → tests/catalog.rs::bad_catalog_columns_name_the_field
- catalog_node_from_row rejects unknown kinds → tests/catalog.rs::bad_catalog_columns_name_the_field
- catalog_node_from_row rejects unknown languages → tests/catalog.rs::bad_catalog_columns_name_the_field
- edge_to_columns stores an absent coordinate as -1 → tests/edges.rs::missing_coordinates_deduplicate_and_legacy_nulls_still_decode
- edge_from_row preserves zero and decodes the absence marker → tests/edges.rs::missing_coordinates_deduplicate_and_legacy_nulls_still_decode
- edge_from_row also accepts a legacy NULL coordinate → tests/edges.rs::missing_coordinates_deduplicate_and_legacy_nulls_still_decode
- edge_from_row ignores invalid optional metadata → tests/edges.rs::broken_optional_metadata_is_ignored_but_bad_required_kinds_fail
- edge_from_row rejects an unknown required kind → tests/edges.rs::broken_optional_metadata_is_ignored_but_bad_required_kinds_fail
