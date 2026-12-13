//! Command-line index maintenance, the `status`, `unlock` and `version` commands and their supporting operations.

pub use cli_index_maintenance::index_maintenance_command;
pub use cli_index_small::{unlock_command, version_command};
pub use cli_index_status::{status_command, StatusCliCommand};
