//! `strip_system_reminders`: the fork's `stripSystemReminders`.

use std::sync::OnceLock;

use regex::Regex;
use tool_support::text::trim_js_whitespace;

const SYSTEM_REMINDER_CLOSE: &str = "</system-reminder>";

/// The prompt the user typed, without the `<system-reminder>…</system-reminder>` blocks Claude Code's desktop app
/// puts in it (which other local sessions are linked, fork #2635). They are the host's status, not the user's words:
/// gated on, they made every turn inject context, and they hid an envelope from the `is_*` checks. Each complete
/// block becomes a newline and the rest is trimmed as JavaScript's `trim` does (U+FEFF too); a `<system-reminder>`
/// with no closing tag after it stays.
pub fn strip_system_reminders(prompt: &str) -> String {
    // A block's attribute run stops at `<`, so a tag left open in pasted text cannot make the scan quadratic.
    static BLOCK: OnceLock<Regex> = OnceLock::new();
    // Only the text up to the last closing tag can hold a complete block; bounding the scan there keeps an unclosed
    // tag from rescanning the tail.
    let Some(end) = prompt.rfind(SYSTEM_REMINDER_CLOSE) else {
        return trim_js_whitespace(prompt).to_string();
    };
    let (head, tail) = prompt.split_at(end + SYSTEM_REMINDER_CLOSE.len());
    let block = BLOCK.get_or_init(|| {
        Regex::new(r"<system-reminder(?:[\s\x{FEFF}&&[^\x{85}]][^<>]*)?>[\s\S]*?</system-reminder>")
            .expect("valid regex")
    });
    let stripped = block.replace_all(head, "\n") + tail;
    trim_js_whitespace(&stripped).to_string()
}
