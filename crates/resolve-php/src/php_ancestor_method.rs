//! `php_ancestor_method`: the method a PHP type reaches past its own.

use crate::is_php_type_kind::is_php_type_kind;
use crate::php_own_method::php_own_method;
use crate::php_supertype_qns::php_supertype_qns;
use resolve_base_model::context::ResolutionContext;
use shared_model::{Language, Node};
use std::collections::HashSet;

/// The method `name` PHP type `decl` reaches past its own (fork `phpAncestorMethod`, `name-matcher.ts:9349-9368`):
/// in each supertype in `php_supertype_qns` order (traits it uses, then what it extends), each PHP type declared
/// under that name, its own method or, depth first, what it reaches in turn. A name is visited once per walk, starting
/// with `decl`'s own. Laravel's `Pivot` takes `getForeignKey` from its trait `AsPivot`, not from `Model` above it.
pub fn php_ancestor_method(decl: &Node, name: &str, ctx: &dyn ResolutionContext) -> Option<Node> {
    let mut seen = HashSet::from([decl.qualified_name.clone()]);
    walk(decl, name, ctx, &mut seen)
}

fn walk(decl: &Node, name: &str, ctx: &dyn ResolutionContext, seen: &mut HashSet<String>) -> Option<Node> {
    for qn in php_supertype_qns(decl, ctx) {
        if !seen.insert(qn.clone()) {
            continue;
        }
        for up in ctx.get_nodes_by_qualified_name(&qn) {
            if up.language != Language::Php || !is_php_type_kind(up.kind) {
                continue;
            }
            if let Some(found) = php_own_method(&up, name, ctx).or_else(|| walk(&up, name, ctx, seen)) {
                return Some(found);
            }
        }
    }
    None
}
