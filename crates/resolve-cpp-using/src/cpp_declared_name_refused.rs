//! `cpp_declared_name_refused`: whether a C or C++ declared-type name gets no edge before any lookup.

use resolve_cpp_templates::CppTemplateMemo;
use resolve_cpp_syntax::cpp_type_segments;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

/// Whether `name`, written in `holder`, is refused before lookup: not a plain type name (`cpp_type_segments`,
/// cpp-supertypes.ts:264-265), or a name not `::`-global starting with a template parameter in scope at the holder
/// (`site.parameters`, cpp-supertypes.ts:267, from `cppTemplateParameters`). A macro's rename of the name is asked
/// on its own (`cpp_declared_lookup` runs for each name), so the rename and the name as written are each refused or
/// not.
pub(crate) fn cpp_declared_name_refused(
    name: &str,
    holder: &Node,
    ctx: &dyn ResolutionContext,
    templates: &CppTemplateMemo,
) -> bool {
    cpp_type_segments(name)
        .is_none_or(|(s, _)| !name.starts_with("::") && templates.parameters(holder, ctx).contains(&s[0]))
}
