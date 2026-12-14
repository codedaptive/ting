# tool-suspects-store

- Unit a candidates apply predicate and inner join → tests/contracts/candidate_rows.rs::unit_a_candidates_apply_predicate_and_inner_join
- Unit a candidate fields come from endpoints and metadata → tests/contracts/candidate_rows.rs::unit_a_candidate_fields_come_from_endpoints_and_metadata
- Unit a candidate ref name JSON coercion → tests/contracts/candidate_rows.rs::unit_a_candidate_ref_name_json_coercion
- Unit a candidate order is edge read order → tests/contracts/candidate_rows.rs::unit_a_candidate_order_is_edge_read_order
- Unit a candidate read errors are returned → tests/contracts/candidate_rows.rs::unit_a_candidate_read_errors_are_returned
- Unit a find suspects ranks real facts from fake reads → tests/contracts/find_suspects.rs::unit_a_find_suspects_ranks_real_facts_from_fake_reads
- Unit a find suspects returns fact read error → tests/contracts/find_suspects.rs::unit_a_find_suspects_returns_fact_read_error
- Unit a std names are language scoped → tests/contracts/store_facts_suspect_facts.rs::unit_a_std_names_are_language_scoped
- Unit a workspace map expands members → tests/contracts/store_facts_suspect_facts.rs::unit_a_workspace_map_expands_members
- Unit a workspace map without root is empty → tests/contracts/store_facts_suspect_facts.rs::unit_a_workspace_map_without_root_is_empty
- Unit a definitions filter name language and kind → tests/contracts/store_facts_suspect_facts.rs::unit_a_definitions_filter_name_language_and_kind
- Unit a imports keep only import nodes in read order → tests/contracts/store_facts_suspect_facts.rs::unit_a_imports_keep_only_import_nodes_in_read_order
- Unit a failures return neutral → tests/contracts/store_facts_suspect_facts.rs::unit_a_failures_return_neutral
- Only the first error is saved until taken and the next error is saved again → tests/contracts/store_facts_take_error.rs::only_the_first_error_is_saved_until_taken_and_the_next_error_is_saved_again
- Unit a take error is none when every read succeeds → tests/contracts/store_facts_take_error.rs::unit_a_take_error_is_none_when_every_read_succeeds
- Empty graph has no candidates → tests/project_handle.rs::empty_graph_has_no_candidates
