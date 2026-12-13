//! Choose the version stamp and watch the files that change it.

mod build_commit;
mod head_watch_lines;

pub use build_commit::build_commit;
pub use head_watch_lines::head_watch_lines;
