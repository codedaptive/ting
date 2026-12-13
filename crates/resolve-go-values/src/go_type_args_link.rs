//! `go_type_args_link`: the type arguments one link of a Go chain gives the name before it.

use resolve_go_syntax::{GoChainLink, GoChainLinkKind};

/// The type arguments link `k` of a Go chain gives the function or type before it, `[T]` of `F[T](…)` or `[int]` of
/// `List[int]{…}`: an index link a call or a composite literal follows. Empty for any other link (fork
/// `goTypeArgsLink`, `src/resolution/name-matcher.ts:27220-27229`).
pub(crate) fn go_type_args_link(links: &[GoChainLink], k: usize) -> String {
    let next = links.get(k + 1).map(|l| l.kind);
    match links.get(k) {
        Some(link)
            if link.kind == GoChainLinkKind::Index
                && matches!(next, Some(GoChainLinkKind::Call | GoChainLinkKind::Composite)) =>
        {
            format!("[{}]", link.text)
        }
        _ => String::new(),
    }
}
