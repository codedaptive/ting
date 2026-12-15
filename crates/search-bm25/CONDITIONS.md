# search-bm25

- A prefix phrase matches tokens starting with it → tests/phrases.rs::a_prefix_phrase_matches_tokens_starting_with_it
- A multi token phrase needs adjacent tokens in one column → tests/phrases.rs::a_multi_token_phrase_needs_adjacent_tokens_in_one_column
- Overlapping instances all count → tests/phrases.rs::overlapping_instances_all_count
- A phrase without tokens occurs nowhere → tests/phrases.rs::a_phrase_without_tokens_occurs_nowhere
- Weights add per instance and a phrase absent from the row adds nothing → tests/score.rs::weights_add_per_instance_and_a_phrase_absent_from_the_row_adds_nothing
- A phrase in most rows gets the clamped idf and missing weights are one → tests/score.rs::a_phrase_in_most_rows_gets_the_clamped_idf_and_missing_weights_are_one
- node_fts_columns returns id, name, qualified name, documentation and signature in order → tests/score.rs::columns
- Missing optional fields keep their empty columns → tests/score.rs::columns
- fts5_idf uses the smoothed log ratio below half, including zero hits → tests/score.rs::frequency
- Exactly half and more clamp to 0.000001 → tests/score.rs::frequency
