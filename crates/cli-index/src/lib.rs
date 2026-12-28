//! Command-line index maintenance, the `status`, `unlock` and `version` commands and their supporting operations.

mod index_support;
mod index_commands;
mod small_commands;
mod stats_command;
mod status_command;
#[cfg(test)] mod initialized;
#[cfg(test)] pub(crate) use initialized::initialized;
#[cfg(test)] #[path = "../build/build_commit.rs"] mod build_commit;
#[cfg(test)] #[path = "../build/build_commit_tests.rs"] mod build_commit_tests;
#[cfg(test)] #[path = "../build/head_watch_lines.rs"] mod head_watch_lines;
#[cfg(test)] #[path = "../build/head_watch_lines_tests.rs"] mod head_watch_lines_tests;
pub use index_commands::index_maintenance_command;
pub use small_commands::{unlock_command, version_command};
pub use stats_command::{stats_command, StatsCliCommand};
pub use status_command::{status_command, status_lineage_of, StatusCliCommand};
