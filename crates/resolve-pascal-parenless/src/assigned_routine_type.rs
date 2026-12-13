//! `assigned_routine_type`: whether the target a parenless Pascal name is assigned to holds a routine.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{Node, NodeKind};

use resolve_pascal_calls::declaration_in_scope;
use resolve_pascal_types::declared_type_text;
use resolve_pascal_outline::{PascalMemo, is_data_kind};
use crate::member_at_path::member_at_path;
use resolve_pascal_routines::routine_type_verdict;

/// Whether `target`'s declared type is a routine type (see `routine_type_verdict`): a local's type written after a
/// `:` (`:TGet`), else the field, property, variable or constant the name reaches in scope (`FOnGet`, see
/// `declaration_in_scope`) or through a receiver (`FEvents.OnGet`, see `member_at_path`). `None` when the target is
/// no such declaration (an enum value is none), or its type is not written or can't be read (the fork's
/// `assignedRoutineType`, pascal-scope.ts:600-610).
pub(crate) fn assigned_routine_type(
    target: &str,
    cls: Option<&Node>,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &PascalMemo,
) -> Option<bool> {
    let links: Vec<&str> = target.split('.').collect();
    let node = match links.as_slice() {
        [local] => match local.strip_prefix(':') {
            Some(written) => return routine_type_verdict(written, 0, ctx, memo),
            None => declaration_in_scope(&local.to_lowercase(), cls, r, ctx, memo)?.node,
        },
        _ => member_at_path(&links, cls, r, ctx, memo)?.node,
    };
    if !is_data_kind(node.kind) || node.kind == NodeKind::EnumMember {
        return None;
    }
    let text = declared_type_text(&node, ctx);
    if text.is_empty() {
        return None;
    }
    routine_type_verdict(&text, 0, ctx, memo)
}
