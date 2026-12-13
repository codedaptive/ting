//! The message for a writer lock another process holds.

use super::WriterLockInfo;
use ::shared::PROGRAM_NAME;
use std::path::Path;

/// What to tell a user whose writer lock at `pid_path` another live process holds (`existing`, None when its
/// record cannot be read), as the fork's `writerLockHeldMessage` without its hint to unset `CODEGRAPH_NO_DAEMON`:
/// who holds it, why only one writer may, how to stop it, and that the file may be deleted only if that
/// process is not a Ting server.
pub fn writer_lock_held_message(existing: Option<&WriterLockInfo>, pid_path: &Path) -> String {
    let who = match existing.filter(|e| e.pid > 0) {
        Some(e) => {
            let mode = if e.mode.is_empty() {
                "unknown"
            } else {
                e.mode.as_str()
            };
            format!("PID {} ({mode} mode)", e.pid)
        }
        None => "another process".to_string(),
    };
    format!(
        "Ting writer lock held by {who}. Only one live MCP writer may serve a project (auto-sync / index). \
         Stop the other server (if it is the shared daemon, stop it with `{PROGRAM_NAME} daemon --stop`; otherwise end \
         the other MCP session). \
         If that process is not a Ting server, delete {}",
        pid_path.display()
    )
}
