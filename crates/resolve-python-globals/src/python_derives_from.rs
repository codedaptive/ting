//! Whether one Python class inherits from another.

use std::collections::HashSet;

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

use resolve_python_builtins::python_bases;

/// Classes visited per question before giving up, the fork's bound on deep or cyclic hierarchies.
const MAX_CLASSES: usize = 16;

/// Whether `cls` inherits from `base` through its bases, at any depth (fork `pythonDerivesFrom`,
/// name-matcher.ts:496-500): `python_bases` of each class, a class visited once, at most sixteen. A class does not
/// derive from itself. The reference is the fork's; `python_bases` reads only the class, so it is not read here.
pub fn python_derives_from(cls: &Node, base: &Node, _r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    derives(cls, base, ctx, &mut HashSet::new())
}

fn derives(cls: &Node, base: &Node, ctx: &dyn ResolutionContext, seen: &mut HashSet<String>) -> bool {
    if seen.len() >= MAX_CLASSES || !seen.insert(cls.id.clone()) {
        return false;
    }
    python_bases(cls, ctx)
        .iter()
        .any(|p| p.id == base.id || derives(p, base, ctx, seen))
}
