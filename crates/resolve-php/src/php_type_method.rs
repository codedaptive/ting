//! `php_type_method`: the method of a PHP type named by its qualified name.

use crate::is_php_type_kind::is_php_type_kind;
use crate::php_ancestor_method::php_ancestor_method;
use crate::php_own_method::php_own_method;
use resolve_base_model::context::ResolutionContext;
use shared_model::{Language, Node};

/// The method `name` of the PHP type qualified `qn`, its own or one it reaches (fork `phpTypeMethod`,
/// `name-matcher.ts:9412-9429`): `None` when the project declares no PHP type of that name, `Some(None)` when it does
/// but none of those declarations has or reaches the method, else `Some(Some(method))` from the first declaration
/// that does. Computed on every call; the fork's per-context memo returns the same value.
pub fn php_type_method(qn: &str, name: &str, ctx: &dyn ResolutionContext) -> Option<Option<Node>> {
    let decls: Vec<Node> = ctx
        .get_nodes_by_qualified_name(qn)
        .into_iter()
        .filter(|n| n.language == Language::Php && is_php_type_kind(n.kind))
        .collect();
    if decls.is_empty() {
        return None;
    }
    Some(
        decls
            .iter()
            .find_map(|decl| php_own_method(decl, name, ctx).or_else(|| php_ancestor_method(decl, name, ctx))),
    )
}
