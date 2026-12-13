//! `initializer_at`: where a declarator's initializer starts (4fdda779 frameworks/react.ts:1763-1779).

use resolve_framework_object_literal::match_bracket;
use resolve_framework_object_literal::skip_string;

/// The offset just past the declarator's `=`, its `: Type` stepped over; `None` when it has no initializer (a `;`,
/// `,`, `}` or `)` comes first, or a bracket or string does not close). `=>` and `==` are no initializer's `=`.
pub fn initializer_at(body: &str, at: usize) -> Option<usize> {
    let b = body.as_bytes();
    let mut i = at;
    while i < b.len() {
        match b[i] {
            b'"' | b'\'' | b'`' => i = skip_string(body, i)?,
            b'{' | b'(' | b'[' => i = match_bracket(body, i)?,
            b'=' if matches!(b.get(i + 1), Some(b'>' | b'=')) => i += 1,
            b'=' => return Some(i + 1),
            b';' | b',' | b'}' | b')' => return None,
            _ => {}
        }
        i += 1;
    }
    None
}
