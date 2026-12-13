//! `declaration_in_scope`: the first declaration a bare Pascal name reaches from a routine.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedBy, UnresolvedRef};
use shared_model::Node;

use resolve_pascal_types::member_in_hierarchy;
use crate::nested_routine_in_scope::nested_routine_in_scope;
use resolve_pascal_units::{own_unit_declaration, unit_declaration, used_unit_files};
use resolve_pascal_outline::{PascalMemo, ScopeFound};

/// Confidence of a member of the class or a declaration of the unit (pascal-scope.ts:497, 501).
const OWN_CONFIDENCE: f64 = 0.9;
/// Confidence of a declaration of a used unit (pascal-scope.ts:506).
const USED_CONFIDENCE: f64 = 0.85;

/// The first declaration `lower` reaches from a routine of class `cls` (`None`: a free routine), whatever it
/// declares (the fork's `declarationInScope`, pascal-scope.ts:480-512): a routine nested in the calling routine or
/// one around it (see `nested_routine_in_scope`); a member of the class or its ancestors (`instance-method`, 0.9);
/// a declaration of the unit (`exact-match`, 0.9); then of the units it uses, last first (`import`, 0.85). `None`
/// when the project declares none of them, as for the System unit's names.
pub fn declaration_in_scope(
    lower: &str,
    cls: Option<&Node>,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &PascalMemo,
) -> Option<ScopeFound> {
    if let Some(nested) = nested_routine_in_scope(lower, r, ctx, memo) {
        return Some(nested);
    }
    let key = format!("{}|{}|{lower}", cls.map_or("", |c| c.id.as_str()), r.file_path);
    let hit = memo.in_scope.borrow().get(&key).cloned();
    if let Some(hit) = hit {
        return hit;
    }
    let found = if let Some(node) = cls.and_then(|c| member_in_hierarchy(c, lower, ctx, memo)) {
        Some(ScopeFound { node, resolved_by: ResolvedBy::InstanceMethod, confidence: OWN_CONFIDENCE })
    } else if let Some(node) = own_unit_declaration(&r.file_path, lower, ctx, memo) {
        Some(ScopeFound { node, resolved_by: ResolvedBy::ExactMatch, confidence: OWN_CONFIDENCE })
    } else {
        used_unit_files(&r.file_path, ctx, memo)
            .iter()
            .rev()
            .find_map(|file| unit_declaration(file, lower, &r.file_path, ctx, memo))
            .map(|node| ScopeFound { node, resolved_by: ResolvedBy::Import, confidence: USED_CONFIDENCE })
    };
    memo.in_scope.borrow_mut().insert(key, found.clone());
    found
}
