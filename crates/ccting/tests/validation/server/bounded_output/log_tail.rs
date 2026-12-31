// codechi:test rit
use std::path::Path;

pub(super) fn log_tail(state: Option<&Path>) -> String {
    let Some(state) = state else {
        return "server.log tail:\n(no state folder)".into();
    };
    let path = state.join("server.log");
    let tail = match std::fs::read_to_string(&path) {
        Ok(text) => {
            let mut lines: Vec<_> = text.lines().rev().take(40).collect();
            lines.reverse();
            lines.join("\n")
        }
        Err(e) => format!("(unreadable: {e})"),
    };
    format!("server.log tail ({}):\n{tail}", path.display())
}
