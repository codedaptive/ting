//! `is_agent_message`: the fork's `isAgentMessage`.

use std::sync::OnceLock;

use regex::Regex;

/// Whether the whole prompt is one `<agent-message …>…</agent-message>` envelope: a subagent's report handed back to
/// the parent session, which the hook also receives (fork #2184). A question that only mentions one is still a
/// prompt. Space is JavaScript's `\s`: Unicode White_Space without U+0085, plus U+FEFF.
pub fn is_agent_message(prompt: &str) -> bool {
    static ENVELOPE: OnceLock<Regex> = OnceLock::new();
    ENVELOPE
        .get_or_init(|| {
            Regex::new(concat!(
                r"\A[\s\x{FEFF}&&[^\x{85}]]*<agent-message(?:[\s\x{FEFF}&&[^\x{85}]][^>]*)?>",
                r"[\s\S]*</agent-message>[\s\x{FEFF}&&[^\x{85}]]*\z",
            ))
            .expect("valid regex")
        })
        .is_match(prompt)
}
