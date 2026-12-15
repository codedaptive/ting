//! `branch_shape`: how one branch of a conditional group reads, for `blank_c_unbalanced_conditional_branches`.

/// `(damaged, balanced)` for a branch whose code lines are `body` (trimmed, comments and literals masked, none
/// empty): balanced when its braces and parentheses each sum to zero; damaged when its braces do not balance or
/// dip below zero (`} else if (…) {`), or it begins with `else` or an expression continuation (`||`, `&&`, `,`, `)`,
/// `:`, `?`), or ends with one (`||`, `&&`, `,`, `(`, `?`, `:`), or ends with a bare `if (…)` / `else if (…)`
/// header. An empty branch is neither.
pub(crate) fn branch_shape(body: &[Vec<u8>]) -> (bool, bool) {
    let (Some(first), Some(last)) = (body.first(), body.last()) else { return (false, true) };
    let (mut depth, mut parens, mut dips) = (0i32, 0i32, false);
    for line in body {
        for &ch in line {
            depth += i32::from(ch == b'{') - i32::from(ch == b'}');
            parens += i32::from(ch == b'(') - i32::from(ch == b')');
            dips |= depth < 0;
        }
    }
    let balanced = depth == 0 && parens == 0;
    let starts_else = first.starts_with(b"else") && first.get(4).is_none_or(|&b| !(b.is_ascii_alphanumeric() || b == b'_'));
    let starts_fragment = [&b"||"[..], b"&&", b",", b")", b":", b"?"].iter().any(|p| first.starts_with(p));
    let ends_fragment = [&b"||"[..], b"&&", b",", b"(", b"?", b":"].iter().any(|p| last.ends_with(p));
    let damaged = depth != 0 || dips || starts_else || starts_fragment || ends_fragment || if_header(last);
    (damaged, balanced)
}

/// `/^(else[ \t]+)?if[ \t]*\(/.test(last) && /\)$/.test(last)`.
fn if_header(last: &[u8]) -> bool {
    let mut t = last;
    if let Some(rest) = t.strip_prefix(b"else") {
        let n = rest.iter().take_while(|&&b| b == b' ' || b == b'\t').count();
        if n > 0 && rest[n..].starts_with(b"if") {
            t = &rest[n..];
        }
    }
    let Some(rest) = t.strip_prefix(b"if") else { return false };
    let rest = &rest[rest.iter().take_while(|&&b| b == b' ' || b == b'\t').count()..];
    rest.starts_with(b"(") && last.ends_with(b")")
}
