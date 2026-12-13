//! `cpp_declared_named`: what one fully qualified C or C++ type name declares, as code at a site sees it.

use crate::cpp_lookup::CppLookup;
use crate::declaration_node::declaration_node;
use resolve_cpp_templates::is_cpp_type;
use shared_model::Node;

/// The C/C++ type declared as `qualified` for code at `lookup`'s site: None when no type it can see is declared so
/// (the lookup goes on), else `Some` of the declaration it stands for (`declaration_node`), the fork's `classNode` for
/// a declared type (cpp-supertypes.ts:374-378), on the qualified name `cpp_type_named` found. `Some(None)` is
/// `declaration_node` finding none to choose, which a visible declaration rules out.
pub(crate) fn cpp_declared_named(qualified: &str, lookup: &CppLookup) -> Option<Option<Node>> {
    let all: Vec<Node> = lookup
        .ctx
        .get_nodes_by_qualified_name(qualified)
        .into_iter()
        .filter(is_cpp_type)
        .collect();
    if !all.iter().any(lookup.visible) {
        return None;
    }
    Some(declaration_node(&all, lookup))
}
