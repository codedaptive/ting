//! The variable that carries the MCP host's pid past a launcher shim.

/// `CCTING_HOST_PPID`: the MCP host's pid when a wrapper sits between it and this process. The parent-pid
/// watchdog also watches that pid, and the client hello names it so the server's dead-client sweep can too.
pub const HOST_PPID_ENV: &str = "CCTING_HOST_PPID";
