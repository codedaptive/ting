//! `go_local_decl`: the Go local or parameter a name means at a position.

use crate::go_local_decl_at::go_local_decl_at;
use resolve_go_declarations::GoDecl;
use crate::go_scope_index::GoScopeIndex;

/// The parameter or local of the Go function around `line` (1-based) and `column` (0-based, in bytes of the line)
/// that `name` means there, if any (fork `goLocalDecl`, `src/resolution/name-matcher.ts:3359-3363`). Go gives an
/// identifier the innermost block declaring it, from the end of its declaration on. A line past the file's end reads
/// as its end.
pub fn go_local_decl(index: &GoScopeIndex, name: &str, line: u32, column: usize) -> Option<GoDecl> {
    if !index.decls.contains_key(name) {
        return None;
    }
    let line_start = usize::try_from(line)
        .ok()
        .and_then(|l| index.line_starts.get(l.checked_sub(1)?).copied())
        .unwrap_or(index.code.len());
    go_local_decl_at(index, name, line_start + column)
}
