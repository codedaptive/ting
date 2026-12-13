# Conditions

- rust_crate_dir_of returns none outside every crate: tests/directory.rs::nearest_complete_directory_wins
- rust_crate_dir_of picks the deepest enclosing directory: tests/directory.rs::nearest_complete_directory_wins
- rust_crate_dir_of requires a complete path component and falls back to the root: tests/directory.rs::nearest_complete_directory_wins
