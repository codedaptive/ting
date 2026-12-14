# tool-support-edges

- File node requires file kind and converts span → tests/cases/blast_store_over_blast_store.rs::file_node_requires_file_kind_and_converts_span
- Overlapping symbols filter nonseeds and sort start end id → tests/cases/blast_store_over_blast_store.rs::overlapping_symbols_filter_nonseeds_and_sort_start_end_id
- Incoming edges sort and classify questionable calls → tests/cases/blast_store_over_blast_store_incoming.rs::incoming_edges_sort_and_classify_questionable_calls
- Empty or unknown incoming filter never reads all kinds → tests/cases/blast_store_over_blast_store_incoming.rs::empty_or_unknown_incoming_filter_never_reads_all_kinds
- Nodes by ids drops missing nodes and converts fields → tests/cases/blast_store_over_blast_store_incoming.rs::nodes_by_ids_drops_missing_nodes_and_converts_fields
- Source paths include all kinds and drop missing sources → tests/cases/blast_store_over_blast_store_incoming.rs::source_paths_include_all_kinds_and_drop_missing_sources
- In degree counts rows of every kind including missing sources → tests/cases/blast_store_over_blast_store_incoming.rs::in_degree_counts_rows_of_every_kind_including_missing_sources
- Marked edges carry confidence and name only → tests/cases/edge_marks_json.rs::marked_edges_carry_confidence_and_name_only
- Marks print in order → tests/cases/edge_marks_text.rs::marks_print_in_order
- Candidate edges follow fork vectors → tests/cases/is_candidate_edge.rs::candidate_edges_follow_fork_vectors
- Edges are marked by the suspects tests → tests/cases/mark_edge.rs::edges_are_marked_by_the_suspects_tests
- Test paths use whole directory names and anchored suffixes → tests/cases/test_path.rs::test_paths_use_whole_directory_names_and_anchored_suffixes
- Missing and null confidence use one → tests/confidence.rs::confidence_inputs
- Booleans, numbers, blank and numeric strings convert to numbers → tests/confidence.rs::confidence_inputs
- Invalid strings, arrays and objects yield NaN → tests/confidence.rs::confidence_inputs
- Integral confidence through both exact bounds, including negative zero, writes an integer → tests/confidence.rs::confidence_output
- Fractional and larger finite values retain floating point precision → tests/confidence.rs::confidence_output
- Nonfinite confidence writes null → tests/confidence.rs::confidence_output

- The graph reader satisfies [all blast queries](../blast-store-api/CONDITIONS.md) → tests/cases/blast_store_over_blast_store.rs::graph_satisfies_blast_contract
