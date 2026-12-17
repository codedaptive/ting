# Conditions

- rust_join and rust_parent_dir keep a root file free of leading slashes: tests/boundaries.rs::project_relative_names
- rust_join and rust_parent_dir preserve nested directories: tests/boundaries.rs::project_relative_names
- rust_module_dir maps a crate root with no parent to the current directory: tests/boundaries.rs::module_ownership
- rust_module_dir and rust_module_name agree for a file and its mod.rs form: tests/boundaries.rs::module_ownership
- rust_module_name keeps a standalone crate root stem: tests/boundaries.rs::module_ownership
- rust_module_path drops crate root names and directory module filenames: tests/boundaries.rs::module_ownership
- rust_module_path takes the innermost source, test, example or benchmark root: tests/boundaries.rs::module_ownership
- rust_module_path preserves unrooted directories: tests/boundaries.rs::module_ownership
- rust_attributes_before returns nested outer attributes nearest first even past the last byte: tests/boundaries.rs::contiguous_attributes
- rust_attributes_before stops at an inner attribute, unmatched bracket or unrelated text: tests/boundaries.rs::contiguous_attributes
- rust_attributes_before at the beginning returns no attributes: tests/boundaries.rs::contiguous_attributes
- base_name returns the last segment or the whole bare name: tests/boundaries.rs::final_segment_preserves_empty_names
- base_name keeps the empty segment of a trailing slash and empty input: tests/boundaries.rs::final_segment_preserves_empty_names
- OWNER_LEVELS keeps the four-directory bound: tests/boundaries.rs::final_segment_preserves_empty_names
