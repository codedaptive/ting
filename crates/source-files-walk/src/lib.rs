//! Walk a directory tree and count paths excluded from the index.

mod collect_included_files;
mod count_unheld_ignored;
mod scan_directory_walk;

pub use collect_included_files::collect_included_files;
pub use count_unheld_ignored::count_unheld_ignored;
pub use scan_directory_walk::scan_directory_walk;
