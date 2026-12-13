# Conditions

- Original source distinguishes paths bare calls macros and tuples: tests/rust_call_shape.rs::original_source_distinguishes_paths_bare_calls_macros_and_tuples
- Utf16 location selects the written occurrence before regex fallback: tests/rust_call_shape.rs::utf16_location_selects_the_written_occurrence_before_regex_fallback
- Continuation search includes twenty lines but not twenty one: tests/rust_call_shape.rs::continuation_search_includes_twenty_lines_but_not_twenty_one
- Call shape does not activate go or non call references: tests/rust_call_shape.rs::call_shape_does_not_activate_go_or_non_call_references
- rust_chained_call_by_name keeps the receiver and tuple positions under the bare key: tests/rust_call_shape.rs::chains_keep_their_receiver_under_the_normalized_key
- rust_chained_call_by_name leaves simple names and a single self field alone: tests/rust_call_shape.rs::chains_keep_their_receiver_under_the_normalized_key
- rust_chained_call_by_name leaves non-Rust and non-call references alone: tests/rust_call_shape.rs::chains_keep_their_receiver_under_the_normalized_key
- is_rust_call_target accepts unknown and path shapes: tests/rust_call_shape.rs::targets_obey_call_shape_and_explicit_wrappers
- is_rust_call_target excludes bare methods, chained functions and tuple receivers: tests/rust_call_shape.rs::targets_obey_call_shape_and_explicit_wrappers
- is_rust_call_target accepts self and rejects unrelated owners for standard methods: tests/rust_call_shape.rs::targets_obey_call_shape_and_explicit_wrappers
- rust_self_wrapper returns the explicit wrapper name: tests/rust_call_shape.rs::targets_obey_call_shape_and_explicit_wrappers
- rust_self_wrapper ignores absent and ordinary signatures: tests/rust_call_shape.rs::targets_obey_call_shape_and_explicit_wrappers
