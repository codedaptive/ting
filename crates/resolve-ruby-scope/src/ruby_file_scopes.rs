//! `ruby_file_scopes`: a file's classes and modules, smallest first.

use std::sync::Arc;

use resolve_type_memo::RubyMemo;
use resolve_base_model::context::ResolutionContext;
use shared_model::{Node, NodeKind};

/// The classes and modules of `file`, of any language, ordered by their span in lines, smallest first, ties in index
/// order (fork `RUBY_FILE_SCOPES`, `name-matcher.ts:9033-9036`): the first that holds a line is the innermost around
/// it. Kept in `memo`.
pub(crate) fn ruby_file_scopes(file: &str, ctx: &dyn ResolutionContext, memo: &RubyMemo) -> Arc<[Node]> {
    if let Some(hit) = memo.file_scopes.lock().ok().and_then(|m| m.get(file).cloned()) {
        return hit;
    }
    let mut scopes: Vec<Node> = ctx
        .shared_nodes_in_file(file)
        .iter()
        .filter(|n| matches!(n.kind, NodeKind::Class | NodeKind::Module))
        .cloned()
        .collect();
    scopes.sort_by_key(|n| i64::from(n.end_line) - i64::from(n.start_line));
    let scopes: Arc<[Node]> = scopes.into();
    if let Ok(mut m) = memo.file_scopes.lock() {
        m.insert(file.to_string(), Arc::clone(&scopes));
    }
    scopes
}
