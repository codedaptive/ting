//! `go_ref_local_decl`: the Go parameter or local a name means where a reference is written.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

use resolve_go_scope::go_local_decl;
use resolve_go_declarations::GoDecl;
use crate::go_ref_line::go_ref_line;
use resolve_go_memo::GoMemo;

/// The parameter or local named `name` that the function around `r`'s position binds there, if any (fork
/// `goLocalDecl`, `src/resolution/name-matcher.ts:3359-3363`). `r`'s UTF-16 column is read as bytes of its line; on a
/// line the file lacks, the column is used as it is.
pub fn go_ref_local_decl(
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &GoMemo,
) -> Option<GoDecl> {
    let index = memo.scopes.index(ctx, &r.file_path)?;
    let column = go_ref_line(r, ctx, &memo.packages)
        .map_or_else(|| usize::try_from(r.column).unwrap_or_default(), |(_, at)| at);
    go_local_decl(&index, name, r.line, column)
}
