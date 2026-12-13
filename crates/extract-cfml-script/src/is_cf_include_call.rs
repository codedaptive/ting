//! The fork's `isCfIncludeCall` (cfscript.ts): `cfinclude(…)`, the function form of `include` and `<cfinclude>`
//! (ACF 11+, Lucee), includes a template rather than calling anything (#2651).

use ::extract_base::tree_sitter::WalkSource;
use ::tree_sitter::Node;

/// Whether `node`'s `function` is the identifier `cfinclude`, in any case.
pub(crate) fn is_cf_include_call(node: Node, source: &WalkSource<'_>) -> bool {
    node.child_by_field_name("function")
        .is_some_and(|f| f.kind() == "identifier" && source.node_text(f).eq_ignore_ascii_case("cfinclude"))
}
