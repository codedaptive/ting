//! `patterns_bind`: whether a file's top-level patterns bind a name (4fdda779 callback-synthesizer.ts:2420-2431).

use crate::binding_element_at::binding_element_at;
use resolve_jsx_syntax::occurrences;
use resolve_jsx_syntax::pos;

/// Whether one of `patterns` (`top_level_patterns`) in `code` binds `name` (`binding_element_at`), so not in a
/// declaration of `require(…)` or `import(…)`.
pub fn patterns_bind(code: &str, patterns: &[(isize, isize)], name: &str) -> bool {
    patterns.iter().any(|&(open, close)| {
        let (Ok(open), Ok(close)) = (usize::try_from(open), usize::try_from(close)) else {
            return false;
        };
        occurrences(code, name, open, close).any(|at| binding_element_at(code, pos(at), pos(name.len())))
    })
}
