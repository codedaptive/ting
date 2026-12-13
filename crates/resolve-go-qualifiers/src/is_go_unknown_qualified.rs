//! `is_go_unknown_qualified`: whether a Go reference is written through a package the file does not import.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

use crate::go_ref_qualification::go_ref_qualification;
use resolve_go_memo::GoMemo;

/// Whether `r` is written through a qualifier that is none of its file's imports as read: `clientv3` in
/// `clientv3.KV` under an unaliased `import "go.etcd.io/etcd/client/v3"`. Which package that is cannot be told from
/// here (fork `isGoUnknownQualified`, `src/resolution/name-matcher.ts:3167-3170`).
pub fn is_go_unknown_qualified(r: &UnresolvedRef, ctx: &dyn ResolutionContext, memo: &GoMemo) -> bool {
    let q = go_ref_qualification(r, ctx, memo);
    q.written.is_some() && q.imported.is_none()
}
