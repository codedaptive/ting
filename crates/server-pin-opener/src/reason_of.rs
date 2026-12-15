//! A failure's reason as one log-sized line (fork 4fdda779 pinned-open.ts:58-62 and 74-77).

/// Characters of a reason kept in a log line (an error message can run to a paragraph); a longer one is cut to
/// this many and "..." is appended. Counted in chars, where the fork counts UTF-16 units: the same for ASCII.
const MAX_REASON_CHARS: usize = 240;

/// `err` with every whitespace run collapsed to one space and trimmed, cut to `MAX_REASON_CHARS` plus "...".
pub(super) fn reason_of(err: &str) -> String {
    let text = err.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.chars().count() <= MAX_REASON_CHARS {
        return text;
    }
    format!("{}...", text.chars().take(MAX_REASON_CHARS).collect::<String>())
}
