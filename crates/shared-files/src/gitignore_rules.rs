//! `GitignoreRules`: a set of gitignore-syntax patterns matched as the fork's npm `ignore` matcher matches them.
//! The fork's `src/extract/discover/ignore`, in shared because tools matches ccting.json `deprioritize` with it.

use ::ignore::gitignore::Gitignore;

/// Patterns in gitignore syntax, rooted at the path they are matched against, built by `from_lines`. Matching is
/// case-insensitive, braces are literal, a line that does not compile is dropped, and a path under an ignored folder
/// stays ignored (`ignores`, `unignores`): what the fork's npm `ignore` matcher does on these points.
pub struct GitignoreRules {
    pub(super) matcher: Gitignore,
}
