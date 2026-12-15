# search-query

- Kinds keep order and repeats and language aliases fold case → tests/queries.rs::kinds_keep_order_and_repeats_and_language_aliases_fold_case
- Quoted values keep spaces and an open quote consumes the rest → tests/queries.rs::quoted_values_keep_spaces_and_an_open_quote_consumes_the_rest
- Unrecognized or empty filters remain text → tests/queries.rs::unrecognized_or_empty_filters_remain_text
- Folded literals match any value in each required family → tests/queries.rs::folded_literals_match_any_value_in_each_required_family
- Fts separates qualifiers and strips operators and specials → tests/queries.rs::fts_separates_qualifiers_and_strips_operators_and_specials
- Edit distance counts case sensitive utf16 edits → tests/queries.rs::edit_distance_counts_case_sensitive_utf16_edits
- Edit budget reports one over for length and substitution excess → tests/queries.rs::edit_budget_reports_one_over_for_length_and_substitution_excess
