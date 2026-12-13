# Synthesized edges

- is_synthesized rejects absent metadata → tests/marker.rs::only_a_non_null_top_level_marker_counts
- is_synthesized ignores nested markers → tests/marker.rs::only_a_non_null_top_level_marker_counts
- is_synthesized rejects null → tests/marker.rs::only_a_non_null_top_level_marker_counts
- is_synthesized accepts false → tests/marker.rs::only_a_non_null_top_level_marker_counts
- is_synthesized accepts zero → tests/marker.rs::only_a_non_null_top_level_marker_counts
- is_synthesized accepts a pass name → tests/marker.rs::only_a_non_null_top_level_marker_counts
