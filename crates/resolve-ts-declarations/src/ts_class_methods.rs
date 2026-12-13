//! `ts_class_methods`: the methods of a name a TS/JS class declares, or the nearest class it extends.

use crate::is_ts_class_member::is_ts_class_member;
use crate::ts_base_walk_depth::TS_BASE_WALK_DEPTH;
use crate::ts_field_memo::TsFieldMemo;
use crate::ts_named_class::ts_named_class;
use resolve_method_owners::declared_supertypes;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::UnresolvedRef;
use ::shared::{Node, NodeKind};

/// The methods named `name` that `cls` declares itself (`is_ts_class_member`), `depth` classes up from where the walk
/// began; when it declares none and `depth` is below `TS_BASE_WALK_DEPTH`, the first non-empty set up each class
/// `cls`'s head extends (`declared_supertypes`), each the class `cls`'s file names by it (`ts_named_class`), a class
/// not found or `cls` itself skipped (fork `tsClassMethods`, `name-matcher.ts:30495-30507`). Empty when none does.
pub(crate) fn ts_class_methods(
    cls: &Node,
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
    memo: &TsFieldMemo,
    depth: usize,
) -> Vec<Node> {
    let own: Vec<Node> = ctx
        .get_nodes_in_file(&cls.file_path)
        .into_iter()
        .filter(|n| n.kind == NodeKind::Method && n.name == name && is_ts_class_member(n, cls))
        .collect();
    if !own.is_empty() || depth >= TS_BASE_WALK_DEPTH {
        return own;
    }
    declared_supertypes(cls, ctx)
        .iter()
        .filter_map(|sup| ts_named_class(sup, cls, r, ctx, imports, memo).filter(|base| base.id != cls.id))
        .map(|base| ts_class_methods(&base, name, r, ctx, imports, memo, depth + 1))
        .find(|found| !found.is_empty())
        .unwrap_or_default()
}
