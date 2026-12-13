//! `go_local_decl_at`: the Go local or parameter a name means at an offset.

use crate::go_scopes_of::go_scopes_of;
use resolve_go_declarations::GoDecl;
use crate::go_scope_index::GoScopeIndex;

/// The parameter or local `name` means at byte offset `at` of the file `index` reads, if any (fork `goLocalDeclAt`,
/// `src/resolution/name-matcher.ts:3365-3372`). Of the ranges strictly holding `at`, the one starting last wins: Go
/// gives an identifier the innermost block declaring it.
pub fn go_local_decl_at(index: &GoScopeIndex, name: &str, at: usize) -> Option<GoDecl> {
    let mut found: Option<&(usize, usize, GoDecl)> = None;
    let scopes = go_scopes_of(index, name);
    for scope in scopes.iter() {
        if at > scope.0 && at < scope.1 && found.is_none_or(|f| scope.0 > f.0) {
            found = Some(scope);
        }
    }
    found.map(|scope| scope.2.clone())
}
