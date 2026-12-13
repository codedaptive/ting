//! `cpp_class_named`: the C or C++ class a spelled name names in the first scope that declares one.

use crate::is_cpp_class::is_cpp_class;
use resolve_base_model::context::ResolutionContext;

/// The qualified name `names` spells in the first of `scopes` (innermost first) where it is a C or C++ class, struct
/// or union: `ns::Base` for `["Base"]` from `["ns", ""]` when `ns::Base` is a class (fork `classNamed`,
/// cpp-type-aliases.ts:567-575). None when no scope declares one.
pub(crate) fn cpp_class_named(
    names: &[String],
    scopes: &[String],
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    let spelled = names.join("::");
    scopes
        .iter()
        .map(|scope| match scope.as_str() {
            "" => spelled.clone(),
            _ => format!("{scope}::{spelled}"),
        })
        .find(|qualified| ctx.get_nodes_by_qualified_name(qualified).iter().any(is_cpp_class))
}
