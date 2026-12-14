# tool-explore-retrieval

- Wide interface expansion obeys quarter budget even without bfs → tests/cases/expand_context.rs::wide_interface_expansion_obeys_quarter_budget_even_without_bfs
- Caps recover connectivity without edges to evicted nodes → tests/cases/expand_context.rs::caps_recover_connectivity_without_edges_to_evicted_nodes
- Leaf entries do not walk and zero budget stays empty → tests/cases/expand_context.rs::leaf_entries_do_not_walk_and_zero_budget_stays_empty
- Identifier patterns precede plain words and common words drop → tests/cases/extract_symbols_from_query.rs::identifier_patterns_precede_plain_words_and_common_words_drop
- Retrieval uses exact prefix and camel infix channels → tests/cases/find_relevant_context.rs::retrieval_uses_exact_prefix_and_camel_infix_channels
- A zero search limit or a zero node budget asks nothing and is not a failure → tests/cases/find_relevant_context.rs::a_zero_search_limit_or_a_zero_node_budget_asks_nothing_and_is_not_a_failure
- A pending graph failure is reported before empty or zero budget success → tests/cases/find_relevant_context.rs::a_pending_graph_failure_is_reported_before_empty_or_zero_budget_success
- Default options admit an exact han filename and not a longer stem → tests/cases/special_entries_matches.rs::default_options_admit_an_exact_han_filename_and_not_a_longer_stem
- A partial han name is not an exact filename → tests/cases/special_entries_matches.rs::a_partial_han_name_is_not_an_exact_filename
- Exact han stems mixed with ascii digits and separators are admitted → tests/cases/special_entries_matches.rs::exact_han_stems_mixed_with_ascii_digits_and_separators_are_admitted
- A dotted han stem matches with or without its extension → tests/cases/special_entries_matches.rs::a_dotted_han_stem_matches_with_or_without_its_extension
- An exact han stem survives a large prefix candidate set → tests/cases/special_entries_matches.rs::an_exact_han_stem_survives_a_large_prefix_candidate_set
- An exact mixed filename leads under a one entry cap → tests/cases/special_entries_matches.rs::an_exact_mixed_filename_leads_under_a_one_entry_cap
- Default options admit a named copybooks declarations and include sites → tests/cases/special_entries_matches.rs::default_options_admit_a_named_copybooks_declarations_and_include_sites
- Explicit kind filters also control file and copybook matches → tests/cases/special_entries_matches.rs::explicit_kind_filters_also_control_file_and_copybook_matches
- Blank query keeps no roots → tests/project_handle.rs::blank_query_keeps_no_roots
- A failed text search reaches the caller even when an exact match exists → tests/cases/find_relevant_context.rs::search_failure_reaches_the_caller
