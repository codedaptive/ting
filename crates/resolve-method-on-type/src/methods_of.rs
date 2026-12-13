//! `methods_of`: the methods of a named type in the reference's language family, matched by qualified name.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::same_language_family;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;
use shared_model::NodeKind;

/// The methods named `method_name` of `r`'s language family whose qualified name is `type_name::method_name` or ends
/// `::type_name::method_name`.
pub fn methods_of(
    type_name: &str,
    method_name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Vec<Node> {
    let want = format!("{type_name}::{method_name}");
    let tail = format!("::{want}");
    ctx.get_nodes_by_name(method_name)
        .into_iter()
        .filter(|m| m.kind == NodeKind::Method && same_language_family(m.language, r.language))
        .filter(|m| m.qualified_name == want || m.qualified_name.ends_with(&tail))
        .collect()
}
