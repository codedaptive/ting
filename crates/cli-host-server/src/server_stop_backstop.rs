//! `SERVER_STOP_BACKSTOP`: how long the detached server's stop may run before the process exits anyway.

use std::time::Duration;

/// The fork's proxy `SHUTDOWN_BACKSTOP_MS` (4fdda779 `src/mcp/proxy.ts:74`) is 20 s: `WORKER_START_SETTLE_MS`
/// (15 s) plus 5 s. Ting has no query worker pool. Eight seconds allows for the builder
/// client's 5 s `stop_wait` and is shorter than `<program> daemon --stop`'s 10 s `SERVER_STOP_WAIT`
/// (`daemon_command.rs`); other shutdown work and scheduling can also take time.
pub(crate) const SERVER_STOP_BACKSTOP: Duration = Duration::from_secs(8);
