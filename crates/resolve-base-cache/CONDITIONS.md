# Conditions

- Regex once cached invalid pattern returns none each time: tests/cases/cached_regex.rs::zut_regex_once_cached_invalid_pattern_returns_none_each_time
- Regex once cached same pattern shares arc on one thread: tests/cases/cached_regex.rs::zut_regex_once_cached_same_pattern_shares_arc_on_one_thread
- Cached regex repeated pattern outlives a flood of one offs: tests/cases/cached_regex.rs::zut_cached_regex_repeated_pattern_outlives_a_flood_of_one_offs
- has_match accepts matching text and rejects a nonmatch: tests/cases/cached_regex.rs::matches_require_a_valid_expression
- Many hits keep exact least recently used order: tests/cases/lru_memo_get.rs::many_hits_keep_exact_least_recently_used_order
- Inserting a key again replaces its answer: tests/cases/lru_memo_insert.rs::inserting_a_key_again_replaces_its_answer
- A capacity of zero keeps nothing: tests/cases/lru_memo_insert.rs::a_capacity_of_zero_keeps_nothing
- A removed key misses and frees its place: tests/cases/lru_memo_remove.rs::a_removed_key_misses_and_frees_its_place
- has_match rejects an invalid expression without unwinding: tests/cases/cached_regex.rs::matches_require_a_valid_expression
- owned_captures returns the full match followed by groups in order: tests/cases/cached_regex.rs::captures_preserve_positions_and_optional_groups
- owned_captures keeps an empty string for unmatched or empty groups: tests/cases/cached_regex.rs::captures_preserve_positions_and_optional_groups
- owned_captures returns no result for an invalid pattern: tests/cases/cached_regex.rs::captures_preserve_positions_and_optional_groups
- owned_captures returns no result for a nonmatch: tests/cases/cached_regex.rs::captures_preserve_positions_and_optional_groups
