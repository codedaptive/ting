# Conditions

- block_at takes the last event strictly before the offset: tests/boundaries.rs::nested_ranges
- block_at uses the source end for an unclosed block: tests/boundaries.rs::nested_ranges
- rust_inner_block_at respects the closing event and the outer block: tests/boundaries.rs::nested_ranges
- rust_fn_at includes both endpoints and prefers the innermost function: tests/boundaries.rs::nested_ranges
- rust_impl_at excludes both braces and prefers the innermost block: tests/boundaries.rs::nested_ranges
- read_impls recognizes traits and implementations and uses the file end for a missing brace: tests/boundaries.rs::nested_ranges
- read_impls ignores a return type using impl and an unfinished generic head: tests/boundaries.rs::nested_ranges
- simple_binding preserves the name offset after optional modifiers: tests/boundaries.rs::names_and_paths
- simple_binding refuses destructuring and disallowed ref patterns: tests/boundaries.rs::names_and_paths
- read_path skips turbofish arguments and stops before a call: tests/boundaries.rs::names_and_paths
- read_path returns no segments at an invalid start and stops before malformed arguments: tests/boundaries.rs::names_and_paths
