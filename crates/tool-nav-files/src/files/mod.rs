//! `files`: the indexed files as a tree, a flat list or by language, as the fork's `handleFiles` prints
//! them. `glob_matches` and `normalize_path_filter` are public for the CLI's `files`, which filters the same way.

mod files_args;
pub mod files_definition;
mod files_format;
mod files_parts;
mod format_files_flat;
mod format_files_grouped;
mod format_files_tree;
pub mod glob_matches;
pub mod handle_files;
mod normalize_path_filter;
mod read_files_args;
pub use files_args::FilesArgs;
pub use files_definition::files_definition;
pub use files_format::FilesFormat;
pub use format_files_flat::format_files_flat;
pub use format_files_grouped::format_files_grouped;
pub use format_files_tree::format_files_tree;
pub use glob_matches::glob_matches;
pub use handle_files::handle_files;
pub use normalize_path_filter::normalize_path_filter;
pub use read_files_args::read_files_args;
