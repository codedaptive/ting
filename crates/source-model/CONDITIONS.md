# Pure source operations

## Language and content

- detect_language matches every built-in extension case-insensitively → tests/classification.rs::names_and_overrides
- detect_language returns Unknown for unrecognized and empty names → tests/classification.rs::names_and_overrides
- detect_language recognizes Play and Erlang names before ordinary suffixes → tests/classification.rs::names_and_overrides
- detect_language applies custom mappings and preserves explicit .inc overrides → tests/classification.rs::names_and_overrides
- detect_language distinguishes Pascal includes and C, C++ and Objective-C headers → tests/classification.rs::names_and_overrides
- detect_language switches Flow JSX to TSX → tests/classification.rs::names_and_overrides
- is_source_file accepts known, overridden and special names → tests/classification.rs::names_and_overrides
- is_source_file rejects unknown or extensionless ordinary names → tests/classification.rs::names_and_overrides
- is_play_routes_file accepts conf/routes and .routes but rejects bare routes → tests/classification.rs::names_and_overrides
- is_erlang_app_file accepts .app and .app.src but rejects plain .src → tests/classification.rs::names_and_overrides
- is_code_file accepts parsed and Linguist programming extensions → tests/classification.rs::names_and_overrides
- is_code_file rejects dotfiles and text → tests/classification.rs::names_and_overrides
- has_flow_pragma reads leading comments after a shebang → tests/classification.rs::pragmas
- has_flow_pragma rejects late, partial, negated and absent tags → tests/classification.rs::pragmas
- has_flow_pragma stops at 4096 UTF-16 units → tests/classification.rs::pragmas
- shopify_theme_root picks the nearest theme and recognizes either marker → tests/classification.rs::theme_markers
- shopify_theme_root rejects folders outside the supplied list → tests/classification.rs::theme_markers
- is_shopify_liquid_json accepts templates and sections in marked themes regardless of case → tests/classification.rs::theme_markers
- is_shopify_liquid_json rejects missing markers → tests/classification.rs::theme_markers
- is_shopify_liquid_json skips lookup for wrong folder, missing stem, newline or suffix → tests/classification.rs::theme_markers
- has_mpeg_ts_extension accepts a case-insensitive .ts with a stem only → tests/classification.rs::packets
- is_mpeg_transport_stream requires sixteen aligned sync bytes → tests/classification.rs::packets
- is_mpeg_transport_stream accepts exactly 1/64 control bytes and rejects one fewer → tests/classification.rs::packets
- indexed_text substitutes the size stamp for absent bytes → tests/content.rs::indexed_bytes
- indexed_text rejects transport streams only at a .ts path → tests/content.rs::indexed_bytes
- indexed_text decodes empty and invalid UTF-8 lossily → tests/content.rs::indexed_bytes
- hash_content returns lowercase SHA-256 of UTF-8 text → tests/limits.rs::text_boundaries
- hash_content accepts empty input → tests/content.rs::indexed_bytes
- utf16_prefix_lossy replaces a split surrogate pair → tests/limits.rs::text_boundaries
- utf16_prefix_lossy handles zero and past-end limits → tests/limits.rs::text_boundaries
- is_valid_utf8 accepts empty input and a BOM and rejects invalid bytes → tests/limits.rs::text_boundaries

## Limits

- oversize_stamp formats zero through the largest byte count → tests/limits.rs::stamps_and_hash_input
- indexed_hash_input requests contents through the inclusive limit → tests/limits.rs::stamps_and_hash_input
- indexed_hash_input never requests contents above the limit → tests/limits.rs::stamps_and_hash_input
- size_exceeded_error records path, size, limit and warning code → tests/limits.rs::diagnostics
- parse_timeout_message reports milliseconds from zero to the maximum → tests/limits.rs::diagnostics
- parse_timeout_result returns no nodes, one error and the budget as duration → tests/limits.rs::diagnostics
- resolve_parse_budget_ms steps at 100000 units → tests/limits.rs::budgets
- resolve_parse_budget_ms caps scaling without lowering a larger base or overflowing → tests/limits.rs::budgets
- resolve_parse_timeout_ms defaults missing, empty, invalid, nonpositive and infinite inputs → tests/limits.rs::budgets
- resolve_parse_timeout_ms floors positive fractions including values below one → tests/limits.rs::budgets
- resolve_parse_timeout_ms reads radix prefixes and saturates large numbers → tests/limits.rs::budgets

## Paths and settings

- normalize_path converts backslashes and preserves empty names → tests/paths.rs::forms
- lexical_path resolves dots, repeated separators and parent steps → tests/paths.rs::forms
- lexical_path returns empty at the root and rejects escapes → tests/paths.rs::forms
- relative_path strips the root and rejects the root itself and unrelated paths → tests/paths.rs::forms
- include_ignored_pattern_for anchors at the root and escapes stars and brackets only → tests/paths.rs::forms
- index_folder_from accepts plain names and defaults missing or invalid ones → tests/paths.rs::skip_folders
- is_index_folder recognizes built-ins, variants and valid custom names → tests/paths.rs::skip_folders
- is_index_folder rejects invalid custom names → tests/paths.rs::skip_folders
- has_git_or_index_part checks whole components only → tests/paths.rs::skip_folders
- include_static_roots gives no roots for no patterns → tests/paths.rs::include_roots
- include_static_roots collapses nested, repeated and literal file roots → tests/paths.rs::include_roots
- include_static_roots expands a leading wildcard to the whole tree → tests/paths.rs::include_roots
- optional_rules omits empty lists and matches supplied patterns without case → tests/paths.rs::ignored_and_unrecognized
- ignore_lines reads CRLF and LF lines → tests/paths.rs::ignored_and_unrecognized
- ignore_lines rejects NUL and invalid UTF-8 and accepts empty input → tests/paths.rs::ignored_and_unrecognized
- defaults_only_ignore excludes dependencies and generated output while keeping hand-written sources → tests/paths.rs::ignored_and_unrecognized
- DefaultIgnore::from_patterns gives project negations precedence over defaults → tests/paths.rs::ignored_and_unrecognized
- DefaultIgnore::ignores applies additional exclusions and build-folder exceptions → tests/paths.rs::ignored_and_unrecognized
- tally_skip skips missing counters, bare dotfiles and names without suffixes → tests/paths.rs::ignored_and_unrecognized
- tally_skip accumulates lowercase extensions split by code and data → tests/paths.rs::ignored_and_unrecognized
- decode_settings returns no snapshot for malformed or non-strict JSON → tests/settings.rs::settings_and_warnings
- decode_settings defaults for non-objects and empty objects → tests/settings.rs::settings_and_warnings
- decode_settings replaces malformed UTF-8 in strings → tests/settings.rs::settings_and_warnings
- decode_settings trims patterns and reports each invalid entry or list → tests/settings.rs::settings_and_warnings
- decode_settings normalizes extension keys and keeps the last valid mapping → tests/settings.rs::settings_and_warnings
- decode_settings fills the shared scan settings and defaults the index folder → tests/settings.rs::settings_and_warnings
- ordered_properties sorts integer keys first and keeps the last duplicate value → tests/settings.rs::properties_and_values
- config_property returns the last definition or none for absent keys and non-objects → tests/settings.rs::properties_and_values

## Text helpers

- js_view preserves ASCII offsets and maps Unicode spaces separately from other units → tests/strings.rs::matching_boundaries
- is_js_space accepts only JS whitespace bytes → tests/strings.rs::spaces_and_words
- is_word accepts only ASCII letters, digits and underscore → tests/strings.rs::spaces_and_words
- word_end stops at a nonword and handles no run or empty input → tests/strings.rs::spaces_and_words
- js_trim removes surrounding spaces and handles blank or empty strings → tests/strings.rs::spaces_and_words
- js_trim_units recognizes UTF-16 whitespace and preserves non-ASCII text → tests/strings.rs::spaces_and_words
- blank_units clamps the end and preserves requested ASCII units → tests/strings.rs::spans_and_comments
- blank_units leaves reversed spans untouched → tests/strings.rs::spans_and_comments
- strip_line_comment removes the first comment unless a line ending follows → tests/strings.rs::spans_and_comments
- strip_line_comment preserves plain and empty lines → tests/strings.rs::spans_and_comments
- index_of searches from an offset and reports missing matches → tests/strings.rs::offsets_and_ranges
- index_of accepts an empty needle up to the end but not beyond → tests/strings.rs::offsets_and_ranges
- line_ranges preserves CR and trailing or empty lines → tests/strings.rs::offsets_and_ranges
- line_starts includes zero and each position after LF → tests/strings.rs::offsets_and_ranges
- line_number handles exact starts, missing starts and offsets past the end → tests/strings.rs::offsets_and_ranges
- is_line_start recognizes zero and positions following CR or LF → tests/strings.rs::offsets_and_ranges
- js_regex rejects invalid syntax and compiles a literal → tests/strings.rs::matching_boundaries
- js_replace_all replaces nonoverlapping matches and preserves unmatched input → tests/strings.rs::matching_boundaries
- paren_group_end rejects excess depth and missing closers and returns past a closed group → tests/strings.rs::matching_boundaries
- quoted_paren_close skips quoted parentheses and rejects unterminated groups → tests/strings.rs::matching_boundaries
- literal_end accepts prefixed characters and rejects digit separators → tests/settings.rs::language_helpers
- RawStrings::mask blanks literal spans only → tests/settings.rs::language_helpers
- RawStrings::restore preserves edits, falls back on length changes and passes through unmasked input → tests/settings.rs::language_helpers
- is_pascal_system_name accepts lowercase intrinsics and rejects mixed case or unknown names → tests/settings.rs::language_helpers
- parse_json reads strict values, rejects empty input and allows comments and trailing commas only in JSONC → tests/settings.rs::properties_and_values
- js_truthy distinguishes empty scalars from containers and nonempty values → tests/settings.rs::properties_and_values
- js_value_string renders null alone and as an empty array field and joins nested values → tests/settings.rs::properties_and_values

## Shared decisions
- project_language gives a marked template priority over a mapping → tests/ownership.rs::marker_precedence
- project_language falls back to overrides and content without a marker → tests/ownership.rs::marker_precedence
- project_source accepts marked templates and rejects unmarked ones → tests/ownership.rs::marker_precedence
- project_source skips marker lookup for ordinary source names → tests/ownership.rs::marker_precedence
- gitlink_embedded_repo_skipped always skips built-in exclusions → tests/ownership.rs::ignore_precedence
- gitlink_embedded_repo_skipped keeps ordinary paths and root-relative opt-ins → tests/ownership.rs::ignore_precedence
- gitlink_embedded_repo_skipped rejects ignored paths without an opt-in → tests/ownership.rs::ignore_precedence
- unlisted_reason checks explicit exclusion before language → tests/ownership.rs::ignore_precedence
- unlisted_reason distinguishes ignored sources from unsupported paths → tests/ownership.rs::ignore_precedence
- ScopeIgnore::new uses the deepest matching repository → tests/ownership.rs::scope_rules
- ScopeIgnore::ignored_directories returns distinct literal entries → tests/ownership.rs::scope_rules
- ScopeIgnore::ignores treats Git directory names literally → tests/ownership.rs::scope_rules
- ScopeIgnore::ignores keeps ancestors of included paths and repositories → tests/ownership.rs::scope_rules
- ScopeIgnore::ignores applies excludes and defaults before explicit includes → tests/ownership.rs::scope_rules
- collapse_ignored_listing returns nothing for no paths → tests/ownership.rs::listing
- collapse_ignored_listing removes ancestors with children and repeated entries → tests/ownership.rs::listing
- collapse_ignored_listing removes Git and index paths → tests/ownership.rs::listing
- skip_folder skips Git and built-in or custom index folders but keeps similar names → tests/ownership.rs::listing
- merge_patterns starts fresh for missing settings and non-object roots → tests/ownership.rs::settings_edits
- merge_patterns replaces a non-array list and terminates the output with a newline → tests/ownership.rs::settings_edits
- merge_patterns rejects malformed JSON with InvalidData → tests/ownership.rs::settings_edits
- merge_patterns retains duplicate strings and appends each new pattern once without trimming → tests/ownership.rs::settings_edits
- merge_patterns drops nonstrings and preserves lone surrogates → tests/ownership.rs::settings_edits
- merge_patterns writes overflowing numbers as null → tests/ownership.rs::settings_edits
- config_warning appends context to plain text → tests/ownership.rs::warning_context
- config_warning interpolates once and handles percent escapes → tests/ownership.rs::warning_context
- config_warning formats numeric, style and string placeholders → tests/ownership.rs::warning_context
- config_warning truncates file names over 10000 UTF-16 units → tests/ownership.rs::warning_context
- js_value_string joins arrays through 256 levels and drops deeper arrays → tests/ownership.rs::array_depth
- decode_settings renders nested diagnostic arrays beyond the Liquid limit → tests/ownership.rs::array_depth
