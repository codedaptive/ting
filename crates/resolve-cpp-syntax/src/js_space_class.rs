//! `JS_SPACE_CLASS`: JavaScript's `\s` as a Rust regex class, for the C and C++ readers ported from the fork.

/// JavaScript's `\s`: White_Space without U+0085, plus U+FEFF (the fork's patterns run in JavaScript).
pub const JS_SPACE_CLASS: &str = r"[\s\x{FEFF}&&[^\x{85}]]";
