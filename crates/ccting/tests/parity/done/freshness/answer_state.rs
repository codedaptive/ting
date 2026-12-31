//! The state a raw answer names, whichever form it is in.
use super::{json_state, split_raw, text_state, NamedState};

/// The state the raw answer `text` (bin/lib.sh's capture form) names: by `json_state` when its stdout opens with `{`
/// or `[` (one JSON document), else by `text_state`. The second value says which: true for JSON.
pub fn answer_state(text: &str) -> (Result<NamedState, String>, bool) {
    let raw = split_raw(text);
    let stdout = raw.stdout.join("\n");
    if stdout.trim_start().starts_with(['{', '[']) {
        (json_state(&stdout), true)
    } else {
        (text_state(&raw), false)
    }
}
