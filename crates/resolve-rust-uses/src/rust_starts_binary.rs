//! `rust_starts_binary`: does a Rust file start a binary of its own?

use std::sync::OnceLock;

use regex::Regex;

fn main_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?m)^(?:pub\s+)?(?:async\s+)?fn\s+main\s*\(|^[ \t]*#!\[\s*no_main\s*\]").expect("literal regex")
    })
}

/// Whether blanked `text` starts a binary of its own: an unindented `fn main(` or a `#![no_main]` (a trybuild case, a
/// fuzz target) (fork 4fdda779 name-matcher.ts:9856).
pub fn rust_starts_binary(text: &str) -> bool {
    main_re().is_match(text)
}
