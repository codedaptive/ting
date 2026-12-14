# tool-support-project

The [project](../tool-protocol/CONDITIONS.md#open-project) and [search](../search-api/CONDITIONS.md) contracts run in `tests/cases/handle.rs::populated_project`.

- open_indexed_project gives different roots independent readers → tests/cases/handle.rs::independent_handles
- Dropping the last handle releases the project → tests/cases/handle.rs::independent_handles
- open resolves a root containing redundant path components → tests/cases/indexed_project_open.rs::opens_the_index_under_the_canonical_root_with_its_sidecar
- graph sees every row written before open → tests/cases/indexed_project_open.rs::opens_the_index_under_the_canonical_root_with_its_sidecar
- opened_stat remains unchanged after the log grows → tests/cases/indexed_project_opened_stat.rs::is_the_stat_taken_before_the_open_and_stays_while_the_files_change
- open_in reads the named index and its own sidecar → tests/cases/handle.rs::named_index_does_not_fall_back_to_the_default
- open_indexed_project_in refuses a missing named index → tests/cases/handle.rs::named_index_does_not_fall_back_to_the_default
- close releases the readers so the same project can open again → tests/cases/handle.rs::named_index_does_not_fall_back_to_the_default
- open_overlay reads a stack in top-to-bottom order → ../tessera-tools/tests/tools/features.rs::overlay
- open_overlay refuses an absent or invalid layer → ../tessera-tools/tests/tools/features.rs::overlay
- open_overlay_in opens every layer in the requested folder → ../tessera-tools/tests/tools/features.rs::overlay
- open_indexed_project_over exposes only the added file’s id above an unchanged base → tests/cases/handle.rs::overlay_project
- open_indexed_project_over_in with no bases opens the plain index → tests/cases/handle.rs::named_index_does_not_fall_back_to_the_default
- open_indexed_project_over_in refuses a missing named base → tests/cases/handle.rs::named_index_does_not_fall_back_to_the_default
- A stale overlay pin reaches the caller as a rebuild diagnostic → ../tessera-tools/tests/tools/features.rs::overlay

- Healthy and absent sidecars keep the existing search order scores and filters → tests/cases/indexed_project_context_search_nodes.rs::healthy_and_absent_sidecars_keep_the_existing_search_order_scores_and_filters
- Unreadable sidecar open errors are returned without like fallback → tests/cases/indexed_project_context_search_nodes.rs::unreadable_sidecar_open_errors_are_returned_without_like_fallback
- A failed reader is reported and released without changing legacy fallback → tests/cases/indexed_project_context_search_nodes.rs::a_failed_reader_is_reported_and_released_without_changing_legacy_fallback
- A sidecar read failure cannot be hidden by a successful like match → tests/cases/indexed_project_context_search_nodes.rs::a_sidecar_read_failure_cannot_be_hidden_by_a_successful_like_match
- Deprioritize config context search nodes damps the same as search nodes → tests/cases/indexed_project_context_search_nodes_ranking.rs::deprioritize_config_context_search_nodes_damps_the_same_as_search_nodes
- Deprioritize config context search nodes keeps the full text error with the config → tests/cases/indexed_project_context_search_nodes_ranking.rs::deprioritize_config_context_search_nodes_keeps_the_full_text_error_with_the_config
- Deprioritize config predicate matches absolute and relative paths under the root → tests/cases/indexed_project_deprioritized_paths.rs::deprioritize_config_predicate_matches_absolute_and_relative_paths_under_the_root
- Deprioritize config predicate never matches a path that leaves the root under a wildcard → tests/cases/indexed_project_deprioritized_paths.rs::deprioritize_config_predicate_never_matches_a_path_that_leaves_the_root_under_a_wildcard
- Deprioritize config predicate is read once per call and a later config reaches the next call → tests/cases/indexed_project_deprioritized_paths.rs::deprioritize_config_predicate_is_read_once_per_call_and_a_later_config_reaches_the_next_call
- Deprioritize config predicate is absent without a pattern → tests/cases/indexed_project_deprioritized_paths.rs::deprioritize_config_predicate_is_absent_without_a_pattern
- Absence needs a sidecar and only live definitions count → tests/cases/indexed_project_indexed_word_matches.rs::absence_needs_a_sidecar_and_only_live_definitions_count
- A missing live row cannot prove a prefix match → tests/cases/indexed_project_indexed_word_matches.rs::a_missing_live_row_cannot_prove_a_prefix_match
- open reports a database error for a missing index and creates no file → tests/cases/indexed_project_open.rs::no_index_is_the_database_open_failure_and_creates_nothing
- sidecar retries a missing sidecar and picks up a later write → tests/cases/indexed_project_search.rs::no_sidecar_is_none_until_one_is_written
- sidecar reports an unreadable sidecar → tests/cases/indexed_project_search.rs::a_sidecar_that_cannot_be_read_is_an_error
- The search ranks the exact name first and filters by kind → tests/cases/indexed_project_search_nodes.rs::the_search_ranks_the_exact_name_first_and_filters_by_kind
- Without a readable sidecar the search still answers by name → tests/cases/indexed_project_search_nodes.rs::without_a_readable_sidecar_the_search_still_answers_by_name
- Deprioritize config search nodes damps the name bonus and takes the path penalty once → tests/cases/indexed_project_search_nodes.rs::deprioritize_config_search_nodes_damps_the_name_bonus_and_takes_the_path_penalty_once
- Deprioritize config search nodes keeps the kind filter and the limit over the damped order → tests/cases/indexed_project_search_nodes.rs::deprioritize_config_search_nodes_keeps_the_kind_filter_and_the_limit_over_the_damped_order
- A text query reads the FTS page its caught error and the like limit → tests/cases/indexed_project_search_nodes_js_limit.rs::a_text_query_reads_the_fts_page_its_caught_error_and_the_like_limit
- A filter only query reads l times 5 as a sqlite limit → tests/cases/indexed_project_search_nodes_js_limit.rs::a_filter_only_query_reads_l_times_5_as_a_sqlite_limit
- Kinds still filter → tests/cases/indexed_project_search_nodes_js_limit.rs::kinds_still_filter
- The raw empty query is paged by sqlite and never cut → tests/cases/indexed_project_search_nodes_js_limit_pages.rs::the_raw_empty_query_is_paged_by_sqlite_and_never_cut
- A filter only query with a path filter reads a filtered page → tests/cases/indexed_project_search_nodes_js_limit_pages.rs::a_filter_only_query_with_a_path_filter_reads_a_filtered_page
- A text hit without a readable sidecar reads l as the like sqlite limit → tests/cases/indexed_project_search_nodes_js_limit_pages_text.rs::a_text_hit_without_a_readable_sidecar_reads_l_as_the_like_sqlite_limit
- A fuzzy only typo follows the JS cap and stop rules → tests/cases/indexed_project_search_nodes_js_limit_pages_text.rs::a_fuzzy_only_typo_follows_the_js_cap_and_stop_rules
- A text query with a path filter reads filtered pages and never errs → tests/cases/indexed_project_search_nodes_js_limit_pages_text.rs::a_text_query_with_a_path_filter_reads_filtered_pages_and_never_errs
- Deprioritize config JS limit ranks the deprioritized symbol below the product one as search nodes does → tests/cases/indexed_project_search_nodes_js_limit_ranking.rs::deprioritize_config_js_limit_ranks_the_deprioritized_symbol_below_the_product_one_as_search_nodes_does
- Deprioritize config JS limit without a config keeps the order and scores → tests/cases/indexed_project_search_nodes_js_limit_ranking.rs::deprioritize_config_js_limit_without_a_config_keeps_the_order_and_scores
- Deprioritize config JS limit rereads the config on each call of one open project → tests/cases/indexed_project_search_nodes_js_limit_ranking.rs::deprioritize_config_js_limit_rereads_the_config_on_each_call_of_one_open_project
- stat_index measures the database and log separately and returns zero for missing files → tests/cases/stat_index.rs::reads_the_database_and_its_wal_and_missing_files_as_empty

- A newly pinned overlay can have no changed files → tests/cases/handle.rs::overlay_project
- The indexed search contract sees documentation and project name tokens → tests/cases/handle.rs::indexed_search
- Graph and traversal read the same Python definition → tests/cases/indexed_project_open.rs::indexed_units
- An absent file has no definitions → tests/cases/indexed_project_open.rs::indexed_units

## Test fixtures

- A symbol takes the supplied location, kind and name → ../tool-node-details/tests/contracts/format_node_details.rs::the_code_is_fenced_and_numbered_from_the_start_line
- graph_project writes a file for each path in the graph → ../tool-node-details/tests/contracts/node_code.rs::the_lines_of_the_node_are_read_from_disk
- source_project preserves the supplied text and line positions → ../tool-node-details/tests/contracts/render_definitions.rs::rit_with_code_up_to_sixteen_bodies_come_whole_and_the_rest_are_listed
- index_at writes a completed index that open_table can open → ../cli-registry/tests/cases/index_roots.rs::zit_tools_index_root_own_index_beats_a_subproject_index_in_every_form
- wire_call carries the requested path, anchor and wire keys unchanged → ../cli-registry/tests/cases/index_roots.rs::zit_tools_index_root_wire_keys_named_like_the_trusted_flag_choose_nothing
- answer dispatches bare and session calls with the supplied builder flag → ../cli-registry/tests/cases/index_roots.rs::zit_tools_index_root_trusted_builder_refuses_an_ancestor_index_above_a_nested_repository
- sentinel_kept verifies the original slot is untouched by selection → ../cli-registry/tests/cases/index_roots.rs::zit_tools_index_root_own_index_beats_a_subproject_index_in_every_form
