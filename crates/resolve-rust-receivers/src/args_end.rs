//! `args_end`: past a call's arguments, `(..)` after an optional turbofish `::<..>` (fork rustCallArgsEnd,
//! name-matcher.ts:29692-29706).

use resolve_rust_tokens::angle_close;
use resolve_rust_tokens::skip_space;
use resolve_rust_blocks::RustScopes;

/// The offset just past the `)` of the call arguments at `from`, or None where no call's arguments start there.
pub(crate) fn args_end(s: &RustScopes, from: usize) -> Option<usize> {
    let mut p = skip_space(s.code.as_bytes(), from);
    if s.code.get(p..)?.starts_with("::") {
        p = skip_space(s.code.as_bytes(), p + 2);
        if s.code.as_bytes().get(p) != Some(&b'<') {
            return None;
        }
        p = skip_space(
            s.code.as_bytes(),
            angle_close(s.code.as_bytes(), p, s.code.len())? + 1,
        );
    }
    (s.code.as_bytes().get(p) == Some(&b'('))
        .then(|| s.close.get(&p).copied().map(|end| end + 1))
        .flatten()
}
