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

- storage_values returns an empty map for empty input → tests/values.rs::values_keep_their_storage_classes
- storage_values preserves null, integer, float and text values → tests/values.rs::values_keep_their_storage_classes
- unresolved_reference_to_columns omits supplied row ids → tests/values.rs::reference_defaults_and_row_identity
- unresolved_reference_to_columns fills missing path and language → tests/values.rs::reference_defaults_and_row_identity
- unresolved_reference_from_row reads optional ids and candidates → tests/values.rs::reference_defaults_and_row_identity
- unresolved_reference_from_row ignores malformed candidates → tests/values.rs::reference_defaults_and_row_identity
- file_record_to_columns caps size at the maximum signed integer → tests/values.rs::file_size_and_legacy_columns
- file_record_from_row reads generated flags and treats an absent flag as false → tests/values.rs::file_size_and_legacy_columns
- file_record_from_row ignores malformed errors → tests/values.rs::file_size_and_legacy_columns
- file_record_from_row rejects negative sizes → tests/values.rs::file_size_and_legacy_columns
- node_to_columns stores missing flags as false → ../store-handle/tests/index/unknown_flags.rs::none_flags_read_back_as_some_false_through_a_reader
- node_from_row reads absent flags as known booleans → ../store-handle/tests/index/unknown_flags.rs::none_flags_read_back_as_some_false_through_a_reader
- KitRow::from_kit preserves the stored column values for decoding → ../store-handle/tests/index/round_trip.rs::what_is_written_reads_back_after_reopening
- ColumnSource::column retrieves stored columns by name → ../store-handle/tests/index/round_trip.rs::what_is_written_reads_back_after_reopening
- sql_row preserves projected file paths and generation flags → ../store-handle/tests/index/operations.rs::reads_specific_to_one_database
- text preserves empty and Unicode strings → tests/values.rs::required_text_distinguishes_missing_and_null
- text reports MissingColumn with the absent name → tests/values.rs::required_text_distinguishes_missing_and_null
- text reports WrongType with the stored null, integer or real value → tests/values.rs::required_text_distinguishes_missing_and_null
