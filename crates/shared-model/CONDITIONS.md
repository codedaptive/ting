# Shared graph and source records

## FunctionFacts
- The body and returned call site round trip with their version → tests/facts.rs::structural_facts_version
- An unversioned record cannot decode as current → tests/facts.rs::structural_facts_version

- ScanConfig defaults to empty patterns and overrides with the standard index folder → tests/settings.rs::defaults
- ParsedConfig starts with the default scan and empty ranking patterns → tests/settings.rs::defaults
- FileFacts omits an empty public type set and reads older rows without it → tests/facts.rs::optional_public_types
- FileFacts preserves named public types → tests/facts.rs::optional_public_types
- NodeKind and EdgeKind preserve the parser's numeric order and names → tests/wire.rs::kernel_indexes_decode_to_the_same_node_and_edge_kinds
- Language accepts every parser language → tests/wire.rs::every_language_the_kernel_extracts_has_a_graph_representation
- ReferenceKind distinguishes function_ref from edge kinds → tests/wire.rs::a_function_value_is_a_reference_and_never_an_edge_kind
- ReferenceKind::from preserves every edge spelling → tests/wire.rs::closed_names
- Node preserves absent modifiers separately from explicit false → tests/wire.rs::an_unspecified_modifier_stays_distinct_from_false_on_the_wire
- UnresolvedReference defaults to calls at zero coordinates with empty names → tests/wire.rs::empty_reference
- UnresolvedReference defaults to no metadata, candidates or row id → tests/wire.rs::empty_reference
- missing_symbols treats a parser loading error as a reindex request regardless of node count → tests/health.rs::each_file_gets_its_index_health_list
- missing_symbols exempts file-level languages without grammar failures → tests/health.rs::each_file_gets_its_index_health_list
- missing_symbols requests reindexing for zero nodes without diagnostics → tests/health.rs::each_file_gets_its_index_health_list
- missing_symbols flags parse warnings even with nodes → tests/health.rs::each_file_gets_its_index_health_list
- missing_symbols flags other errors only without nodes → tests/health.rs::each_file_gets_its_index_health_list
- missing_symbols ignores unrelated warnings and successful parses → tests/health.rs::each_file_gets_its_index_health_list
- NodeKind formats, parses and serializes every declared spelling → tests/wire.rs::closed_names
- NodeKind rejects empty and unknown names and non-string JSON → tests/wire.rs::closed_names
- EdgeKind formats, parses and serializes every declared spelling → tests/wire.rs::closed_names
- EdgeKind rejects empty and unknown names and non-string JSON → tests/wire.rs::closed_names
- Language formats, parses and serializes every declared spelling → tests/wire.rs::closed_names
- Language rejects empty and unknown names and non-string JSON → tests/wire.rs::closed_names
- Severity formats, parses and serializes every declared spelling → tests/wire.rs::closed_names
- Severity rejects empty and unknown names and non-string JSON → tests/wire.rs::closed_names
- Visibility formats, parses and serializes every declared spelling → tests/wire.rs::closed_names
- Visibility rejects empty and unknown names and non-string JSON → tests/wire.rs::closed_names
- Provenance formats, parses and serializes every declared spelling → tests/wire.rs::closed_names
- Provenance rejects empty and unknown names and non-string JSON → tests/wire.rs::closed_names
- ReferenceKind formats, parses and serializes every declared spelling → tests/wire.rs::closed_names
- ReferenceKind rejects empty and unknown names and non-string JSON → tests/wire.rs::closed_names

- node preserves the ID, kind, names, language and path including empty paths and Unicode → tests/fixture.rs::node_preserves_identity_and_starts_without_modifiers
- node spans ten lines from zero through the largest start with a representable end → tests/fixture.rs::node_preserves_identity_and_starts_without_modifiers
- node starts with zero columns and timestamp and no optional flags or annotations → tests/fixture.rs::node_preserves_identity_and_starts_without_modifiers
- EdgeKind rejects function_ref → tests/wire.rs::a_function_value_is_a_reference_and_never_an_edge_kind
- as_str and Display agree for every node, edge, reference, language, visibility, severity and provenance → tests/wire.rs::closed_names
