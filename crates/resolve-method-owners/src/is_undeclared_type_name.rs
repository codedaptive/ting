//! `is_undeclared_type_name`: a type name the project declares no owner of.

use resolve_receiver_words::is_method_owner_kind;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::same_language_family;
use resolve_base_model::types::UnresolvedRef;

/// Whether `type_name` is capitalized and no class, struct, union or interface of the reference's language family has
/// that name (fork `isUndeclaredTypeName`): a receiver of such a type (`String s`, `let d = JSONDecoder()`) calls
/// that outside type's method, never a same-named project method.
pub fn is_undeclared_type_name(
    type_name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> bool {
    type_name.starts_with(|c: char| c.is_ascii_uppercase())
        && !ctx
            .get_nodes_by_name(type_name)
            .iter()
            .any(|n| is_method_owner_kind(n) && same_language_family(n.language, r.language))
}
