# Conditions

- Invalid patterns leave valid cached patterns available: tests/byte_windows.rs::invalid_patterns_leave_valid_cached_patterns_available
- Byte classes accept a window cut inside a character: tests/byte_windows.rs::byte_classes_accept_a_window_cut_inside_a_character
- type_reference_edge points from the caller to the supplied type, including an empty ID: tests/byte_windows.rs::qualified_calls_refer_to_the_type_at_the_call_site
- type_reference_edge preserves the column and line from zero through the maximum: tests/byte_windows.rs::qualified_calls_refer_to_the_type_at_the_call_site
- type_reference_edge marks a heuristic reference with type-qualified-call confidence 0.8: tests/byte_windows.rs::qualified_calls_refer_to_the_type_at_the_call_site
