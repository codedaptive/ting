//! Choose the files to index and explain why a path was skipped.

mod build_scope_ignore;
mod build_scope_ignore_with;
mod git_visible_files;
mod listed_under_other_case;
mod scan_directory;
mod scan_directory_with_options;
mod would_index;
mod would_index_all;

pub use build_scope_ignore::build_scope_ignore;
pub use scan_directory::scan_directory;
pub use scan_directory_with_options::scan_directory_with_options;
pub use would_index::would_index;
pub use would_index_all::would_index_all;
