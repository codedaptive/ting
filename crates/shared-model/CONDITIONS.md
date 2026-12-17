# Shared records

- node preserves the ID, kind, names, language and path including empty paths and Unicode → tests/fixture.rs::node_preserves_identity_and_starts_without_modifiers
- node spans ten lines from zero through the largest start with a representable end → tests/fixture.rs::node_preserves_identity_and_starts_without_modifiers
- node starts with zero columns and timestamp and no optional flags or annotations → tests/fixture.rs::node_preserves_identity_and_starts_without_modifiers
- missing_symbols requests reindexing on a parser load failure even with symbols or a file-level language → tests/health.rs::each_file_gets_its_index_health_list
- missing_symbols ignores zero-node file-level languages with ordinary parse errors → tests/health.rs::each_file_gets_its_index_health_list
- missing_symbols requests reindexing on zero nodes with missing or empty errors → tests/health.rs::each_file_gets_its_index_health_list
- missing_symbols reports parse_error at any severity with or without nodes → tests/health.rs::each_file_gets_its_index_health_list
- missing_symbols counts other error-severity entries only without nodes → tests/health.rs::each_file_gets_its_index_health_list
- missing_symbols ignores other warnings and successful extractions → tests/health.rs::each_file_gets_its_index_health_list
- NodeKind and EdgeKind names match kernel buffer order → tests/wire.rs::kernel_indexes_decode_to_the_same_node_and_edge_kinds
- Language accepts every kernel language → tests/wire.rs::every_language_the_kernel_extracts_has_a_graph_representation
- ReferenceKind maps all edge names and also accepts function_ref → tests/wire.rs::a_function_value_is_a_reference_and_never_an_edge_kind
- EdgeKind rejects function_ref → tests/wire.rs::a_function_value_is_a_reference_and_never_an_edge_kind
- Node preserves the distinction between a missing flag and explicit false → tests/wire.rs::an_unspecified_modifier_stays_distinct_from_false_on_the_wire
- as_str and Display agree for every node, edge, reference, language, visibility, severity and provenance → tests/wire.rs::names_round_trip_and_unknown_names_fail
- FromStr and serde round-trip all variant names → tests/wire.rs::names_round_trip_and_unknown_names_fail
- FromStr and serde reject empty and unknown names → tests/wire.rs::names_round_trip_and_unknown_names_fail
