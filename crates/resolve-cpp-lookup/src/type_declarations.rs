//! `type_declarations`: the C and C++ declarations of a name that can stand for a type or a scope.

use crate::cpp_lookup::CppLookup;
use shared_model::{Language, Node, NodeKind};

/// What declares a type name in a scope, besides an alias (fork `DECLARING_KINDS`, cpp-type-aliases.ts:30-32).
const DECLARING_KINDS: [NodeKind; 7] = [
    NodeKind::Class,
    NodeKind::Struct,
    NodeKind::Union,
    NodeKind::Enum,
    NodeKind::Interface,
    NodeKind::Namespace,
    NodeKind::Module,
];

/// The C and C++ aliases and declaring kinds named `name` that code at `lookup`'s site can see (fork
/// `typeDeclarations`, cpp-type-aliases.ts:337-346).
pub(crate) fn type_declarations(name: &str, lookup: &CppLookup) -> Vec<Node> {
    lookup
        .ctx
        .get_nodes_by_name(name)
        .into_iter()
        .filter(|n| {
            matches!(n.language, Language::C | Language::Cpp)
                && (n.kind == NodeKind::TypeAlias || DECLARING_KINDS.contains(&n.kind))
                && (lookup.visible)(n)
        })
        .collect()
}
