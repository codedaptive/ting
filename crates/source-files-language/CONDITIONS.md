# Source language

- detect_language prioritizes full names over case-insensitive suffixes → tests/detection.rs::full_names_take_precedence_over_case_insensitive_extensions
- detect_language distinguishes headers, Flow and include files by content → tests/detection.rs::file_contents_disambiguate_headers_flow_and_include_files
- detect_language honors overrides including explicit include mappings → tests/detection.rs::lets_an_override_win_and_never_second_guesses_an_inc_mapping
- detect_language selects Liquid only for a marked template with a root → tests/detection.rs::reads_a_theme_json_template_as_liquid_only_inside_a_theme
- is_code_file separates code from data and extensionless names → tests/detection.rs::classifies_code_files
- is_mpeg_transport_stream requires sixteen aligned packets and a binary payload → tests/video.rs::transport_streams_need_sixteen_aligned_sync_bytes_and_binary_payloads
- is_source_file accepts ordinary names without a root → tests/detection.rs::discovery_checks_markers_and_overrides
- is_source_file requires markers for theme templates → tests/detection.rs::discovery_checks_markers_and_overrides
- is_source_file accepts extra suffixes only with an override → tests/detection.rs::discovery_checks_markers_and_overrides
