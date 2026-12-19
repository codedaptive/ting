use super::WriterLockInfo;
use ::shared::PROGRAM_NAME;
use std::path::Path;

pub fn writer_lock_held_message(existing: Option<&WriterLockInfo>, pid_path: &Path) -> String {
    let who = match existing.filter(|e| e.pid > 0) {
        Some(e) => {
            let mode = if e.mode.is_empty() {
                "unknown"
            } else {
                e.mode.as_str()
            };
            match &e.state_dir {
                Some(dir) => format!("PID {} ({mode} mode, state dir {dir})", e.pid),
                None => format!("PID {} ({mode} mode)", e.pid),
            }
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
