# Source js

- js_regex handles Unicode spaces and carriage returns → tests/matching.rs::space_class_takes_the_unicode_spaces_and_dot_stops_at_carriage_return
- js_regex keeps escaped spaces and brackets in classes → tests/matching.rs::classes_keep_space_escapes_and_literal_brackets
- js_regex uses ASCII words and multiline boundaries → tests/matching.rs::word_and_boundary_are_ascii_and_m_reads_lines
- js_view preserves one byte per UTF-16 unit → tests/matching.rs::one_byte_per_utf16_unit
- js_replace_all preserves non-ASCII units and matches their whitespace → tests/matching.rs::keeps_non_ascii_units_and_reads_their_spaces
- quoted_paren_close skips literals and escaped characters → tests/matching.rs::skips_literals_and_escapes
- paren_group_end enforces the supplied depth limit → tests/matching.rs::matches_groups_up_to_the_depth
