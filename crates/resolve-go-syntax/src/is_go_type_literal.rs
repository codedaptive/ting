//! `is_go_type_literal`: whether a Go type's text is a type literal.

use resolve_go_packages::is_go_ident_byte;

/// Whether `text` starts a type literal, which declares no method of its own: `[`, `<-`, or the word `map`, `chan`,
/// `func`, `struct` or `interface` (fork `GO_TYPE_LITERAL`, `src/resolution/name-matcher.ts:26849-26850`).
pub fn is_go_type_literal(text: &str) -> bool {
    text.starts_with('[')
        || text.starts_with("<-")
        || ["map", "chan", "func", "struct", "interface"].iter().any(|word| {
            text.strip_prefix(word).is_some_and(|rest| !rest.as_bytes().first().is_some_and(|&c| is_go_ident_byte(c)))
        })
}
