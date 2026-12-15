# search-rank

- Terms are prefixes ranked by bm25 with the name weighted highest → tests/cases/fts_candidates.rs::terms_are_prefixes_ranked_by_bm25_with_the_name_weighted_highest
- A multi token phrase needs its tokens adjacent in one column → tests/cases/fts_candidates.rs::a_multi_token_phrase_needs_its_tokens_adjacent_in_one_column
- Equal scores keep row order and filters come before offset and limit → tests/cases/fts_candidates.rs::equal_scores_keep_row_order_and_filters_come_before_offset_and_limit
- A term without tokens adds nothing and alone matches nothing → tests/cases/fts_candidates.rs::a_term_without_tokens_adds_nothing_and_alone_matches_nothing
- Ids the store no longer holds are dropped → tests/cases/fts_candidates.rs::ids_the_store_no_longer_holds_are_dropped
- search_results_json preserves the CLI fields and JavaScript number semantics → tests/cases/json.rs::result_rows_keep_the_cli_shape_and_javascript_number_semantics
- Only unfiltered SQL pages reject noninteger limits → tests/cases/limits.rs::only_unfiltered_sql_pages_reject_noninteger_limits
- A rejected FTS limit leaves the reader usable → tests/cases/limits.rs::a_rejected_fts_limit_leaves_the_reader_usable
- Without a sidecar like finds camel case parts and fuzzy finds typos → tests/cases/search_nodes.rs::without_a_sidecar_like_finds_camel_case_parts_and_fuzzy_finds_typos
- An exact name cut off by the FTS fetch is supplemented and ranked first → tests/cases/search_nodes.rs::an_exact_name_cut_off_by_the_fts_fetch_is_supplemented_and_ranked_first
- An empty query keeps the filter only order and length → tests/cases/search_nodes.rs::an_empty_query_keeps_the_filter_only_order_and_length
- A filter only query is rescored with the raw query and cut → tests/cases/search_nodes.rs::a_filter_only_query_is_rescored_with_the_raw_query_and_cut
- A deprioritized path loses to the same name elsewhere → tests/cases/search_nodes.rs::a_deprioritized_path_loses_to_the_same_name_elsewhere
- A discarded sidecar is dropped and the search falls back → tests/cases/search_nodes.rs::a_discarded_sidecar_is_dropped_and_the_search_falls_back
- Overlay nodes outside the sidecar compete for the FTS page → tests/cases/search_nodes.rs::overlay_nodes_outside_the_sidecar_compete_for_the_fts_page
- Default searches take 100 from offset zero without kind, language, project or overlay settings → tests/cases/limits.rs::defaults_and_explicit_limit
- search_nodes_core obeys an explicit zero Rust or JavaScript limit over the option default → tests/cases/limits.rs::defaults_and_explicit_limit
