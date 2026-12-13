//! `is_regex_start_before`: can a `/` after this text open a regex literal?

use std::sync::OnceLock;

use regex::Regex;

fn pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(
            r"(?:^|[=(:,)!&|?;{}\[\]+*%~^<>-]|(?-u:\b)(?:return|throw|case|yield|await|else|do|typeof|void|delete|new|in|of|instanceof))\s*$",
        )
        .expect("the regex-start pattern is a valid regex")
    })
}

/// Whether `before` (the text just before a `/`, up to about 32 bytes) ends in expression-start punctuation or a
/// keyword, so the `/` can open a regex literal rather than divide (fork `REGEX_START_BEFORE`). A heuristic: callers
/// that act on a guess must tolerate it being wrong. A word boundary is ASCII, as in the fork's JS `\b`.
pub fn is_regex_start_before(before: &str) -> bool {
    pattern().is_match(before)
}
