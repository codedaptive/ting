//! `pascal_supertypes`: the supertypes a Pascal class's head names, memoized for the scope rules.

use std::rc::Rc;

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

use resolve_pascal_outline::PascalMemo;
use resolve_method_owners::declared_supertypes;

/// `declared_supertypes`' Pascal answer for the class, memoized by its id for the scope rules (the fork's
/// `ancestorsOf` reads `declaredSupertypes`, pascal-scope.ts:751).
pub(crate) fn pascal_supertypes(cls: &Node, ctx: &dyn ResolutionContext, memo: &PascalMemo) -> Rc<[String]> {
    let hit = memo.supertypes.borrow().get(&cls.id).cloned();
    if let Some(hit) = hit {
        return hit;
    }
    let supers: Rc<[String]> = declared_supertypes(cls, ctx).into();
    memo.supertypes.borrow_mut().insert(cls.id.clone(), Rc::clone(&supers));
    supers
}
