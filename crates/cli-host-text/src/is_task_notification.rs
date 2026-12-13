//! `is_task_notification`: the fork's `isTaskNotification`.

use std::sync::OnceLock;

use regex::Regex;

/// Whether the whole prompt is one `<task-notification>…</task-notification>` envelope. Claude Code sends one as a
/// user message when a background agent finishes, and the hook receives it like a typed prompt (fork #1832); a
/// question that only mentions the marker is still a prompt. The space around it is JavaScript's `\s`: Unicode
/// White_Space without U+0085, plus U+FEFF.
pub fn is_task_notification(prompt: &str) -> bool {
    static ENVELOPE: OnceLock<Regex> = OnceLock::new();
    ENVELOPE
        .get_or_init(|| {
            Regex::new(concat!(
                r"\A[\s\x{FEFF}&&[^\x{85}]]*<task-notification>",
                r"[\s\S]*</task-notification>[\s\x{FEFF}&&[^\x{85}]]*\z",
            ))
            .expect("valid regex")
        })
        .is_match(prompt)
}
