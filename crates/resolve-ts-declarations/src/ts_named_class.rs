//! `ts_named_class`: the class a name stands for in a TS/JS class's file.

use crate::ts_field_memo::TsFieldMemo;
use crate::ts_imported_node::ts_imported_node;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::UnresolvedRef;
use ::shared::{Language, Node, NodeKind};
use std::sync::atomic::Ordering;
use std::sync::PoisonError;

/// The class `name` names in `from`'s file (fork `tsNamedClass`, `name-matcher.ts:30919-30938`): when the file
/// imports `name`, the class or component its import resolves to, through aliases and re-exports
/// (`ts_imported_node`), else nothing; without such an import, the first class of that name the file declares.
///
/// The answer is kept in `memo` by `from`'s file and language and `name` (fork `tsNamedClass`'s memo, :30919-30938):
/// the import probe takes those from `from` and nothing else of `r` on its path is read. A Python `from` is the
/// exception: its probe reads the line and column `r` gives, so its answer is worked out each time, never kept, and
/// counted in `position_probes`.
pub(crate) fn ts_named_class(
    name: &str,
    from: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
    memo: &TsFieldMemo,
) -> Option<Node> {
    if from.language == Language::Python {
        memo.position_probes.fetch_add(1, Ordering::Relaxed);
        return named_class(name, from, r, ctx, imports);
    }
    let key = (from.file_path.clone(), from.language, name.to_owned());
    if let Some(hit) = memo.named_classes.lock().unwrap_or_else(PoisonError::into_inner).get(&key) {
        return hit.clone();
    }
    let found = named_class(name, from, r, ctx, imports);
    memo.named_classes.lock().unwrap_or_else(PoisonError::into_inner).insert(key, found.clone());
    found
}

/// `ts_named_class`'s answer, worked out.
fn named_class(
    name: &str,
    from: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
) -> Option<Node> {
    match ts_imported_node(name, from, r, ctx, imports) {
        Some(imported) => imported.filter(|n| matches!(n.kind, NodeKind::Class | NodeKind::Component)),
        None => ctx
            .shared_nodes_in_file(&from.file_path)
            .iter()
            .find(|n| n.kind == NodeKind::Class && n.name == name)
            .cloned(),
    }
}
