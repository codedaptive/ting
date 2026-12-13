//! `is_cross_session_message`: the fork's `isCrossSessionMessage`.

use std::sync::OnceLock;

use regex::Regex;

/// Whether the whole prompt is one `<cross-session-message …>…</cross-session-message>` envelope: a message another
/// local Claude Code session sent to this one, which the hook also receives (fork #2635). A question that only
/// mentions one is still a prompt. Space is JavaScript's `\s`: Unicode White_Space without U+0085, plus U+FEFF.
pub fn is_cross_session_message(prompt: &str) -> bool {
    static ENVELOPE: OnceLock<Regex> = OnceLock::new();
    ENVELOPE
        .get_or_init(|| {
            Regex::new(concat!(
                r"\A[\s\x{FEFF}&&[^\x{85}]]*<cross-session-message(?:[\s\x{FEFF}&&[^\x{85}]][^>]*)?>",
                r"[\s\S]*</cross-session-message>[\s\x{FEFF}&&[^\x{85}]]*\z",
            ))
            .expect("valid regex")
        })
        .is_match(prompt)
}
