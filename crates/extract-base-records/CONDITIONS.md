# Conditions

- `parsed_by_language and yields_symbols` — counts parsed symbol files in input order including zeroes: tests/counts.rs::counts_parsed_symbol_files_in_input_order_including_zeroes
- `KERNEL_LANGUAGES and TS_SIDE_LANGUAGES` — kernel and fallback routes cover the registered languages once: tests/counts.rs::kernel_and_fallback_routes_cover_the_registered_languages_once
- `has_generated_header` — flags every banner the marker table claims: tests/headers.rs::flags_every_banner_the_marker_table_claims
- `has_generated_header` — does not flag the precision cases: tests/headers.rs::does_not_flag_the_precision_cases
- `has_generated_header` — reads a banner behind a byte order mark: tests/headers.rs::reads_a_banner_behind_a_byte_order_mark
- `detect_generated_file` — is true for an unnamed bundle: tests/headers.rs::is_true_for_an_unnamed_bundle
- `has_generated_header` — header ends at sixty lines or 8192 utf16 units: tests/headers.rs::header_ends_at_sixty_lines_or_8192_utf16_units
