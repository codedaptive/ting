# Conditions

- go_window moves split UTF-8 boundaries inward: tests/names.rs::windows_shrink_inward
- go_window clamps oversized ranges: tests/names.rs::windows_shrink_inward
- go_window returns empty for reversed and empty ranges: tests/names.rs::windows_shrink_inward
- is_go_type_keyword recognizes five type introducers and excludes ordinary names: tests/names.rs::parameters_share_the_written_type
- go_func_params distributes a group type to every name: tests/names.rs::parameters_share_the_written_type
- go_func_params skips unnamed and blank parameters: tests/names.rs::parameters_share_the_written_type
- go_short_decls retains call names and value positions: tests/names.rs::short_declarations_track_value_positions_and_scopes
- go_short_decls distinguishes headers and cases and skips blank names: tests/names.rs::short_declarations_track_value_positions_and_scopes
- go_short_decls recognizes a package-qualified literal: tests/names.rs::short_declarations_track_value_positions_and_scopes
- go_var_decls retains a single written type: tests/names.rs::grouped_specs_skip_bracketed_values
- go_var_decls records grouped constants outside multiline values: tests/names.rs::grouped_specs_skip_bracketed_values
- matches_pattern follows the compiled expression on hits and misses: tests/names.rs::missing_patterns_never_match
- matches_pattern returns false when compilation failed: tests/names.rs::missing_patterns_never_match
