# ProjectHandle
- IndexedProject supplies the graph and resolver definitions to the shared contract → tests/cases/indexed_project_open.rs::indexed_units

## context_search_nodes
- Healthy and absent sidecars keep the existing search order scores and filters → tests/cases/indexed_project_context_search_nodes.rs::healthy_and_absent_sidecars_keep_the_existing_search_order_scores_and_filters
- Unreadable sidecar open errors are returned without like fallback → tests/cases/indexed_project_context_search_nodes.rs::unreadable_sidecar_open_errors_are_returned_without_like_fallback
- A failed reader is reported and released without changing legacy fallback → tests/cases/indexed_project_context_search_nodes.rs::a_failed_reader_is_reported_and_released_without_changing_legacy_fallback
- A sidecar read failure cannot be hidden by a successful like match → tests/cases/indexed_project_context_search_nodes.rs::a_sidecar_read_failure_cannot_be_hidden_by_a_successful_like_match

## context_search_nodes_ranking
- Context search nodes damps the same as search nodes → tests/cases/indexed_project_context_search_nodes_ranking.rs::deprioritize_config_context_search_nodes_damps_the_same_as_search_nodes
- Context search nodes keeps the full text error with the config → tests/cases/indexed_project_context_search_nodes_ranking.rs::deprioritize_config_context_search_nodes_keeps_the_full_text_error_with_the_config

## deprioritized_paths
- Predicate matches absolute and relative paths under the root → tests/cases/indexed_project_deprioritized_paths.rs::deprioritize_config_predicate_matches_absolute_and_relative_paths_under_the_root
- Predicate never matches a path that leaves the root under a wildcard → tests/cases/indexed_project_deprioritized_paths.rs::deprioritize_config_predicate_never_matches_a_path_that_leaves_the_root_under_a_wildcard
- Predicate is read once per call and a later config reaches the next call → tests/cases/indexed_project_deprioritized_paths.rs::deprioritize_config_predicate_is_read_once_per_call_and_a_later_config_reaches_the_next_call
- Predicate is absent without a pattern → tests/cases/indexed_project_deprioritized_paths.rs::deprioritize_config_predicate_is_absent_without_a_pattern

## indexed_word_matches
- Absence needs a sidecar and only live definitions count → tests/cases/indexed_project_indexed_word_matches.rs::absence_needs_a_sidecar_and_only_live_definitions_count
- A missing live row cannot prove a prefix match → tests/cases/indexed_project_indexed_word_matches.rs::a_missing_live_row_cannot_prove_a_prefix_match

## open
- Opens the index under the canonical root with its sidecar → tests/cases/indexed_project_open.rs::opens_the_index_under_the_canonical_root_with_its_sidecar
- No index is the database open failure and creates nothing → tests/cases/indexed_project_open.rs::no_index_is_the_database_open_failure_and_creates_nothing

## opened_stat
- Is the stat taken before the open and stays while the files change → tests/cases/indexed_project_opened_stat.rs::is_the_stat_taken_before_the_open_and_stays_while_the_files_change

## search
- No sidecar is none until one is written → tests/cases/indexed_project_search.rs::no_sidecar_is_none_until_one_is_written
- A sidecar that cannot be read is an error → tests/cases/indexed_project_search.rs::a_sidecar_that_cannot_be_read_is_an_error

## search_nodes
- The search ranks the exact name first and filters by kind → tests/cases/indexed_project_search_nodes.rs::the_search_ranks_the_exact_name_first_and_filters_by_kind
- Without a readable sidecar the search still answers by name → tests/cases/indexed_project_search_nodes.rs::without_a_readable_sidecar_the_search_still_answers_by_name
- Search nodes damps the name bonus and takes the path penalty once → tests/cases/indexed_project_search_nodes.rs::deprioritize_config_search_nodes_damps_the_name_bonus_and_takes_the_path_penalty_once
- Search nodes keeps the kind filter and the limit over the damped order → tests/cases/indexed_project_search_nodes.rs::deprioritize_config_search_nodes_keeps_the_kind_filter_and_the_limit_over_the_damped_order

## search_nodes_js_limit
- A text query reads the fts page its caught error and the like limit → tests/cases/indexed_project_search_nodes_js_limit.rs::a_text_query_reads_the_fts_page_its_caught_error_and_the_like_limit
- A filter only query reads l times 5 as a sqlite limit → tests/cases/indexed_project_search_nodes_js_limit.rs::a_filter_only_query_reads_l_times_5_as_a_sqlite_limit
- Kinds still filter → tests/cases/indexed_project_search_nodes_js_limit.rs::kinds_still_filter

## search_nodes_js_limit_pages
- The raw empty query is paged by sqlite and never cut → tests/cases/indexed_project_search_nodes_js_limit_pages.rs::the_raw_empty_query_is_paged_by_sqlite_and_never_cut
- A filter only query with a path filter reads a filtered page → tests/cases/indexed_project_search_nodes_js_limit_pages.rs::a_filter_only_query_with_a_path_filter_reads_a_filtered_page

## search_nodes_js_limit_pages_text
- A text hit without a readable sidecar reads l as the like sqlite limit → tests/cases/indexed_project_search_nodes_js_limit_pages_text.rs::a_text_hit_without_a_readable_sidecar_reads_l_as_the_like_sqlite_limit
- A fuzzy only typo follows the js cap and stop rules → tests/cases/indexed_project_search_nodes_js_limit_pages_text.rs::a_fuzzy_only_typo_follows_the_js_cap_and_stop_rules
- A text query with a path filter reads filtered pages and never errs → tests/cases/indexed_project_search_nodes_js_limit_pages_text.rs::a_text_query_with_a_path_filter_reads_filtered_pages_and_never_errs

## search_nodes_js_limit_ranking
- Js limit ranks the deprioritized symbol below the product one as search nodes does → tests/cases/indexed_project_search_nodes_js_limit_ranking.rs::deprioritize_config_js_limit_ranks_the_deprioritized_symbol_below_the_product_one_as_search_nodes_does
- Js limit without a config keeps the order and scores → tests/cases/indexed_project_search_nodes_js_limit_ranking.rs::deprioritize_config_js_limit_without_a_config_keeps_the_order_and_scores
- Js limit rereads the config on each call of one open project → tests/cases/indexed_project_search_nodes_js_limit_ranking.rs::deprioritize_config_js_limit_rereads_the_config_on_each_call_of_one_open_project

## stat_index
- Reads the database and its wal and missing files as empty → tests/cases/stat_index.rs::reads_the_database_and_its_wal_and_missing_files_as_empty

## with_indexed_project
- Finds each opened project from its own handle → tests/cases/with_indexed_project.rs::finds_each_opened_project_from_its_own_handle
- Another openers handle is not an indexed project → tests/cases/with_indexed_project.rs::another_openers_handle_is_not_an_indexed_project
- The seam keeps no reference to a project → tests/cases/with_indexed_project.rs::the_seam_keeps_no_reference_to_a_project
