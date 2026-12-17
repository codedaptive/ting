//! The state dir a command, or `serve --mcp`, reaches the machine server through.

use ::ccsrv_daemon::state_dir;
use std::io::Write;
use std::path::{Path, PathBuf};

/// The state dir of the machine server a command asks, read from `env` (one variable's value by name;
/// `std::env::var(..).ok()` in the binary) as `ServeEnv::from_process` reads it: `CCTING_STATE_DIR`,
/// `XDG_STATE_HOME`, and `HOME` when non-empty (`state_dir`). `CCTING_NO_DAEMON` set to any value changes
/// nothing: one line on `err` says it is ignored (server spec rule 42). Err is `state_dir`'s sentence naming the
/// bad value, or the missing home (rule 43); the caller prints it and exits 1, except `prompt-hook`, which prints
/// nothing and exits 0 (rule 44).
pub fn command_state_dir(env: &dyn Fn(&str) -> Option<String>, err: &mut dyn Write) -> Result<PathBuf, String> {
    if env("CCTING_NO_DAEMON").is_some() {
        // A failed write to stderr leaves nothing to tell; the command goes on through the server.
        let _ = writeln!(err, "CCTING_NO_DAEMON is ignored: this command answers through the Ting server.");
    }
    let home = env("HOME").filter(|home| !home.is_empty());
    state_dir(&::server_host_proxy::daemon::TING,
        env("CCTING_STATE_DIR").as_deref(),
        env("XDG_STATE_HOME").as_deref(),
        home.as_deref().map(Path::new),
    )
}
