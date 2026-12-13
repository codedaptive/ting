//! `inherited_method`: the nearest method of a name among a class's ancestors.

use crate::own_method::own_method;
use crate::superclasses_of::superclasses_of;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::shared::Node;
use std::collections::HashSet;

/// How far up a class's ancestry a `super` call is looked for (fork `MAX_ANCESTRY`, `js-super-calls.ts:23-24`).
const MAX_ANCESTRY: usize = 8;

/// The nearest method named `name` of `cls`'s ancestors, static or instance as `is_static` asks (fork
/// `inheritedMethod`, `js-super-calls.ts:107-123`): the classes `cls` `extends` first, then theirs, level by level up
/// to `MAX_ANCESTRY` levels, each class visited once; within a level, the first parent that declares it. `imports`
/// resolves each class file's imports to the parents its `extends` clause names (`superclasses_of`).
pub(crate) fn inherited_method(
    cls: &Node,
    name: &str,
    is_static: bool,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
) -> Option<Node> {
    let mut seen: HashSet<String> = HashSet::from([cls.id.clone()]);
    let mut level = superclasses_of(cls, ctx, imports);
    for _ in 0..MAX_ANCESTRY {
        if level.is_empty() {
            break;
        }
        let mut next = Vec::new();
        for parent in level {
            if !seen.insert(parent.id.clone()) {
                continue;
            }
            if let Some(own) = own_method(&parent, name, is_static, ctx) {
                return Some(own);
            }
            next.extend(superclasses_of(&parent, ctx, imports));
        }
        level = next;
    }
    None
}
