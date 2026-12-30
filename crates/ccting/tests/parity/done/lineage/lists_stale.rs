use super::super::freshness::{split_raw, text_state, RawAnswer};
use super::super::stdout_json;

pub fn lists_stale(raw: &str, file: &str) -> bool {
    if file.is_empty() {
        return false;
    }
    let parts = split_raw(raw);
    match stdout_json(&parts.stdout) {
        Some(answer) => {
            let listed = answer["staleFiles"].as_array().is_some_and(|files| files.iter().any(|f| f == file));
            listed
                && answer["completeness"]["reasons"]
                    .as_array()
                    .is_some_and(|reasons| reasons.iter().any(|reason| reason["kind"] == "stale"))
        }
        None => text_lists_stale(&parts, file),
    }
}

fn text_lists_stale(parts: &RawAnswer, file: &str) -> bool {
    let Ok(state) = text_state(parts) else { return false };
    if !state.stale.iter().any(|stale| stale == file) {
        return false;
    }
    let lines = if parts.stdout.iter().any(|line| !line.trim().is_empty()) { &parts.stdout } else { &parts.stderr };
    lines
        .iter()
        .position(|line| line.starts_with("Stale: "))
        .and_then(|at| at.checked_sub(1))
        .is_some_and(|at| lines[at].starts_with("May be missing edges: "))
}
