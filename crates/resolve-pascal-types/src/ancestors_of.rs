//! `ancestors_of`: a Pascal class and its ancestors the project declares.

use std::collections::HashSet;
use std::rc::Rc;

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

use resolve_pascal_units::class_named;
use crate::pascal_supertypes::pascal_supertypes;
use resolve_pascal_outline::PascalMemo;

/// How many generations of ancestors are read (the fork's `MAX_HIERARCHY_DEPTH`, pascal-scope.ts:74).
const MAX_HIERARCHY_DEPTH: usize = 8;

/// The class, then its supertypes, then theirs, generation by generation for eight generations, each class once;
/// a supertype is the class its name names from the file that declares the class it heads (the fork's
/// `ancestorsOf`, pascal-scope.ts:737-760).
pub(crate) fn ancestors_of(cls: &Node, ctx: &dyn ResolutionContext, memo: &PascalMemo) -> Rc<[Node]> {
    let hit = memo.ancestors.borrow().get(&cls.id).cloned();
    if let Some(hit) = hit {
        return hit;
    }
    let mut order: Vec<Node> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut frontier = vec![cls.clone()];
    for _ in 0..MAX_HIERARCHY_DEPTH {
        if frontier.is_empty() {
            break;
        }
        let mut next = Vec::new();
        for c in frontier {
            if !seen.insert(c.id.clone()) {
                continue;
            }
            for name in pascal_supertypes(&c, ctx, memo).iter() {
                next.extend(class_named(name, &c.file_path, 0, ctx, memo));
            }
            order.push(c);
        }
        frontier = next;
    }
    let order: Rc<[Node]> = order.into();
    memo.ancestors.borrow_mut().insert(cls.id.clone(), Rc::clone(&order));
    order
}
