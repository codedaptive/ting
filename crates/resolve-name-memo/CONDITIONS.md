# Conditions

- ref_line strips CR and converts UTF-16 columns to byte offsets: tests/sites.rs::source_sites_count_utf16_and_strip_cr
- ref_line rejects a missing file, line zero and lines past the end: tests/sites.rs::absent_lines_and_non_calls_are_distinct
- has_no_receiver_on_line treats unreadable sites as bare: tests/sites.rs::absent_lines_and_non_calls_are_distinct
- has_no_receiver_on_line rejects a missing name on a readable line: tests/sites.rs::source_sites_count_utf16_and_strip_cr
- has_no_receiver_on_line detects the dot from either end of the name: tests/sites.rs::source_sites_count_utf16_and_strip_cr
- is_receiver_less_call accepts bare calls and rejects a preceding dot: tests/sites.rs::source_sites_count_utf16_and_strip_cr
- is_receiver_less_call rejects a missing line, dotted name and non-call: tests/sites.rs::absent_lines_and_non_calls_are_distinct
- ExactNameMemo::file remembers unreadable files: tests/sites.rs::absent_lines_and_non_calls_are_distinct
- ExactNameMemo::clear allows a missing file to appear: tests/sites.rs::absent_lines_and_non_calls_are_distinct
- ExactNameMemo::package_objects runs the scanner only once until cleared: tests/sites.rs::cached_scopes_are_replaced_on_clear
- PythonMemo::clear drops the line cache: tests/sites.rs::cached_scopes_are_replaced_on_clear
- kotlin_file_scope caches an empty scope for an unreadable file: tests/sites.rs::cached_scopes_are_replaced_on_clear
- kotlin_file_scope reads package, aliased and star imports after clearing: tests/sites.rs::cached_scopes_are_replaced_on_clear
