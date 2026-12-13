//! `rust_field_chain_at`: a field chain or struct literal written at an offset (fork rustFieldChainAt,
//! name-matcher.ts:29708-29768).

use crate::args_end::args_end;
use resolve_rust_tokens::angle_close;
use resolve_rust_tokens::ident_at;
use resolve_rust_tokens::skip_space;
use resolve_rust_blocks::RustScopes;

/// A field chain or a struct literal at `from` in a Rust file's blanked text, read up to `limit`: where it ends, how
/// many fields it reads (`.inner`, `.0`), and whether its root writes its type. A typed root is a struct literal
/// (`X { .. }`, `A::B { .. }`, `X::<T> { .. }`) or a parenthesised field chain (`(&self.inner)`); a bare root is one
/// lowercase or `_` segment (a local, a parameter or `self`). None for anything else: a path's value, a call, a macro,
/// a range, a tuple (name-matcher.ts:29708-29715).
pub(crate) fn rust_field_chain_at(
    s: &RustScopes,
    from: usize,
    limit: usize,
) -> Option<(usize, usize, bool)> {
    let code = s.code.get(..limit.min(s.code.len()))?;
    let (root_end, typed) = if code.as_bytes().get(from) == Some(&b'(') {
        (paren_root(s, from, limit)?, true)
    } else {
        path_root(s, code, from, limit)?
    };
    let (end, hops) = field_hops(s, code, root_end);
    Some((end, hops, typed))
}

/// A paren group that closes before `limit` and holds, after an optional `&` / `&mut`, a chain ending exactly at the
/// close that reads a field or is typed; the root ends after the close (name-matcher.ts:29720-29731).
fn paren_root(s: &RustScopes, from: usize, limit: usize) -> Option<usize> {
    let b = s.code.as_bytes();
    let end = *s.close.get(&from)?;
    if end >= limit {
        return None;
    }
    let mut q = skip_space(b, from + 1);
    if b.get(q) == Some(&b'&') {
        q = skip_space(b, q + 1);
        let word = |c: &u8| c.is_ascii_alphanumeric() || *c == b'_';
        if s.code.get(q..)?.starts_with("mut") && !b.get(q + 3).is_some_and(word) {
            q = skip_space(b, q + 3);
        }
    }
    let (inner_end, hops, typed) = rust_field_chain_at(s, q, end)?;
    (skip_space(b, inner_end) == end && (hops > 0 || typed)).then_some(end + 1)
}

/// A path root: a struct literal (typed, ending after its braces) or one lowercase or `_` segment (bare)
/// (name-matcher.ts:29732-29756).
fn path_root(s: &RustScopes, code: &str, from: usize, limit: usize) -> Option<(usize, bool)> {
    let b = s.code.as_bytes();
    let (path_end, segments, last) = path_at(code, from)?;
    let mut q = skip_space(b, path_end);
    // `Wrapper::<u8> { .. }`: the literal's type arguments; the fork reads them within 512 bytes (:29738-29743).
    if s.code.get(q..)?.starts_with("::") {
        let lt = skip_space(b, q + 2);
        if b.get(lt) != Some(&b'<') {
            return None;
        }
        q = skip_space(b, angle_close(b, lt, lt + 512)? + 1);
    }
    if last.starts_with(|c: char| c.is_ascii_uppercase()) && b.get(q) == Some(&b'{') {
        let end = *s.close.get(&q)?;
        return (end < limit).then_some((end + 1, true));
    }
    (segments == 1 && last.starts_with(|c: char| c.is_ascii_lowercase() || c == '_'))
        .then_some((from + last.len(), false))
}

/// The `::`-joined path at `from` (`^(?:[A-Za-z_]\w*\s*::\s*)*[A-Za-z_]\w*`, name-matcher.ts:29733): its end, its
/// segment count and its last segment.
fn path_at(code: &str, from: usize) -> Option<(usize, usize, &str)> {
    let b = code.as_bytes();
    let mut last = ident_at(code, from)?;
    let mut end = from + last.len();
    let mut segments = 1;
    loop {
        let q = skip_space(b, end);
        if !code.get(q..)?.starts_with("::") {
            break;
        }
        let at = skip_space(b, q + 2);
        let Some(next) = ident_at(code, at) else {
            break;
        };
        last = next;
        end = at + next.len();
        segments += 1;
    }
    Some((end, segments, last))
}

/// The `.field` / `.0` hops after `p`, stopping at `..`, `.await`, a method call or `code`'s end
/// (name-matcher.ts:29757-29767): where the chain ends and how many hops it reads.
fn field_hops(s: &RustScopes, code: &str, mut p: usize) -> (usize, usize) {
    let b = code.as_bytes();
    let mut hops = 0;
    loop {
        let q = skip_space(b, p);
        if b.get(q) != Some(&b'.') || b.get(q + 1) == Some(&b'.') {
            return (p, hops);
        }
        let at = skip_space(b, q + 1);
        let digits = b[at..].iter().take_while(|c| c.is_ascii_digit()).count();
        let id = ident_at(code, at).map_or(digits, str::len);
        if id == 0 || code.get(at..at + id) == Some("await") || args_end(s, at + id).is_some() {
            return (p, hops);
        }
        p = at + id;
        hops += 1;
    }
}
