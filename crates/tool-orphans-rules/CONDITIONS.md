# tool-orphans-rules

- Recognizes only listed language and type pairs → tests/cases/external_requirements.rs::recognizes_only_listed_language_and_type_pairs
- Fallback walks attributes comments and blanks but not code → tests/cases/has_attribute.rs::fallback_walks_attributes_comments_and_blanks_but_not_code
- Fallback limits lookback to five lines → tests/cases/has_attribute.rs::fallback_limits_lookback_to_five_lines
- Call guess uses resolution rules and the edges target path → tests/cases/is_guess.rs::call_guess_uses_resolution_rules_and_the_edges_target_path
- Non calls use confidence boundaries even for unknown kinds → tests/cases/is_guess.rs::non_calls_use_confidence_boundaries_even_for_unknown_kinds
- Path last segment drops generic arguments → tests/cases/last_segment.rs::path_last_segment_drops_generic_arguments
- A test name wins before runtime entry checks → tests/classification.rs::test_names_and_entry_points_precede_ordinary_declarations
- An ordinary function is kept and a top-level main is an entry → tests/classification.rs::test_names_and_entry_points_precede_ordinary_declarations
- A requirement five edges away proves implementation and a sixth edge does not → tests/classification.rs::indexed_holder_stops_at_five_hops_and_handles_cycles
