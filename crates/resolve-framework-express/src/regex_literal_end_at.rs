//! The closing `/` of a regex literal, or nothing when the `/` divides (fork 4fdda779
//! src/resolution/frameworks/express.ts:365-369, :431-456).

use ::strip_comments::strip_comments::is_regex_start_before;
use regex::Regex;
use std::sync::LazyLock;

// express.ts:369. What may follow a regex literal's close: flags, then a member access, a separator or closing
// bracket, `&&`, `||`, or the end of the line or of the window. `\b` is ASCII, as in JavaScript.
static REGEX_END_AFTER: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r"^[dgimsuyv]*[ \t]*(?:\.\s*(?:test|exec|source|flags|global|lastIndex)(?-u:\b)|[,;)\]}:?]|&&|\|\||\r?\n|$)",
    )
    .ok()
});

// express.ts:445, :455: the fork tests the 32 UTF-16 units before the `/` and the 23 after its close
// (`slice(end + 1, end + 24)`).
const BEFORE_UNITS: usize = 32;
const AFTER_UNITS: usize = 23;

/// Byte offset of the `/` closing the regex literal that the `/` at `i` opens, or `None` when it divides. It opens
/// only after expression-start punctuation or a keyword, and not after `)`, `]`, `}`, a postfix `!` or `++`/`--`; it
/// closes on the same line outside a `[...]` class; and what follows the close must be able to end a regex. Treating
/// a division (`(a - b) / total * 100) / 100`, JSX `</li>...</ul>`) as a regex would hide a bracket.
pub(crate) fn regex_literal_end_at(safe: &str, i: usize) -> Option<usize> {
    let b = safe.as_bytes();
    if follows_operand(&b[..i]) || !is_regex_start_before(window_before(safe, i)) {
        return None;
    }
    let end = body_close(b, i)?;
    let after = window_after(&safe[end + 1..]);
    REGEX_END_AFTER.as_ref().is_some_and(|re| re.is_match(after)).then_some(end)
}

/// Whether the text before the `/`, past spaces and tabs, ends an operand: a closing bracket, a postfix `!` after a
/// word character, `$`, `)` or `]` (`done! / total`), or `++`/`--` (express.ts:440-444).
fn follows_operand(before: &[u8]) -> bool {
    let Some(p) = before.iter().rposition(|&c| c != b' ' && c != b'\t') else {
        return false;
    };
    let prev = p.checked_sub(1).map(|q| before[q]);
    match before[p] {
        b')' | b']' | b'}' => true,
        b'!' => prev.is_some_and(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'$' | b')' | b']')),
        c @ (b'+' | b'-') => prev == Some(c),
        _ => false,
    }
}

/// The closing `/` on the same line, skipping escaped bytes and slashes inside a `[...]` class (express.ts:446-454).
fn body_close(b: &[u8], i: usize) -> Option<usize> {
    let mut end = i + 1;
    let mut in_class = false;
    while end < b.len() && b[end] != b'\n' {
        match b[end] {
            b'\\' => end += 1,
            b'[' => in_class = true,
            b']' => in_class = false,
            b'/' if !in_class => return Some(end),
            _ => {}
        }
        end += 1;
    }
    None
}

/// The text before byte `i` covering `BEFORE_UNITS` UTF-16 units, cut at a char boundary: a char the fork's cut
/// would split is kept whole, since neither half of it can match the regex-start test.
fn window_before(safe: &str, i: usize) -> &str {
    let head = &safe[..i];
    let mut units = 0;
    for (at, c) in head.char_indices().rev() {
        units += c.len_utf16();
        if units >= BEFORE_UNITS {
            return &head[at..];
        }
    }
    head
}

/// The start of `tail` covering `AFTER_UNITS` UTF-16 units, cut at a char boundary: a char the fork's cut would
/// split is kept whole, so the window's end-of-text alternative cannot match before it.
fn window_after(tail: &str) -> &str {
    let mut units = 0;
    for (at, c) in tail.char_indices() {
        if units >= AFTER_UNITS {
            return &tail[..at];
        }
        units += c.len_utf16();
    }
    tail
}
