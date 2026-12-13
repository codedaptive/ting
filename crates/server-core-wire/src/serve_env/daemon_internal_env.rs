//! The variable that marks the detached server process.

/// `CCTING_DAEMON_INTERNAL`: set by `spawn_detached_server` on the process it starts. With it, `serve --mcp`
/// is the machine server itself and never starts another; without it, `serve --mcp` is a launcher.
pub const DAEMON_INTERNAL_ENV: &str = "CCTING_DAEMON_INTERNAL";
