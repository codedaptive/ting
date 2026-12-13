//! A plain `const`/`let`/`var` declaration of a name (4fdda779 name-matcher.ts:13736).
//!
//! The fork's pattern is `\b(?:const|let|var)\s+NAME(?![\w$])(?!\s*[,\]}])`; Rust's `regex` has no look-around, so
//! the word boundary before and both look-aheads are checked by hand around each match, trying every start.

use resolve_framework_object_literal::skip_js_space;

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Whether `text` declares `name` with a plain `const`, `let` or `var`: never a destructuring (`const { name } =`),
/// and never the first of several names (`let name, other`), whose `,` the fork's second look-ahead refuses.
pub(crate) fn js_declares_name(text: &str, name: &str) -> bool {
    // JavaScript's `\s`: White_Space without U+0085, plus U+FEFF.
    let pattern = format!(
        r"(?:const|let|var)[\s\x{{FEFF}}&&[^\x{{85}}]]+{}",
        regex::escape(name)
    );
    let Some(declaration) = resolve_base_cache::cached_regex::cached_regex(&pattern) else {
        return false;
    };
    let bytes = text.as_bytes();
    let mut from = 0;
    while let Some(m) = declaration.find_at(text, from) {
        let bounded = m.start() == 0 || !is_word_byte(bytes[m.start() - 1]);
        let name_ends = bytes
            .get(m.end())
            .is_none_or(|&b| !is_word_byte(b) && b != b'$');
        let next = skip_js_space(text, m.end());
        let not_listed = !matches!(bytes.get(next), Some(b',' | b']' | b'}'));
        if bounded && name_ends && not_listed {
            return true;
        }
        // The keyword is ASCII, so the byte after a match's start is a char boundary.
        from = m.start() + 1;
    }
    false
}
