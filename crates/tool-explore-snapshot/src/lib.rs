//! Read the indexed file and check whether its contents are current.

mod file_snapshot;
mod read_explore_file;

pub use file_snapshot::FileSnapshot;
pub use read_explore_file::read_explore_file;
