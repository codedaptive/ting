//! `is_go_outside_type`: whether a written Go type comes from a package outside the project.

use std::sync::LazyLock;

use regex::Regex;
use resolve_base_model::context::ResolutionContext;

use resolve_go_memo::GoMemo;
use crate::is_go_outside_package::is_go_outside_package;

/// The qualifier of a written type, after any pointer, reference or blank: `sync` in `*sync.Mutex`.
static QUALIFIER: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^[*&\s]*([A-Za-z_][A-Za-z0-9_]*)\s*\.").ok());

/// Whether a Go type as a declaration writes it (`sync.Mutex`, `*testing.T`) comes through `file_path`'s import of a
/// package from outside the project (fork `isGoOutsideType`, `src/resolution/name-matcher.ts:3240-3247`). False for
/// no type, or a type written bare.
pub fn is_go_outside_type(
    written: Option<&str>,
    file_path: &str,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> bool {
    let qualifier = written.zip(QUALIFIER.as_ref()).and_then(|(w, re)| re.captures(w)).and_then(|c| c.get(1));
    qualifier.is_some_and(|q| is_go_outside_package(q.as_str(), file_path, ctx, go))
}
