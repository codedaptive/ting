# search-segments

- Unicode decomposition drops marks and preserves other letters → tests/normalization.rs::unicode_decomposition_drops_marks_and_preserves_other_letters
- Runs of letters are normalized before lookup → tests/normalization.rs::runs_of_letters_are_normalized_before_lookup
- Plural lookup retains the original and all viable singular keys → tests/normalization.rs::plural_lookup_retains_the_original_and_all_viable_singular_keys
- Caps candidates and skips unsegmented script runs → tests/prose.rs::caps_candidates_and_skips_unsegmented_script_runs
- Drops digit only sub 4 char and stop words → tests/prose.rs::drops_digit_only_sub_4_char_and_stop_words
- Dedupes in order of appearance → tests/prose.rs::dedupes_in_order_of_appearance
- Does not invent segments for plain prose → tests/words.rs::does_not_invent_segments_for_plain_prose
- Orders prose words before segments → tests/words.rs::orders_prose_words_before_segments
