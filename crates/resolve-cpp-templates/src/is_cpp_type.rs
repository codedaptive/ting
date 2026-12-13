//! `is_cpp_type`: whether a node is a C or C++ type a member or an alias can be declared with.

use shared_model::{Language, Node, NodeKind};

/// What a member's type can name (fork `TYPE_KINDS`, cpp-supertypes.ts:73): a class, struct, union, enum or alias.
const TYPE_KINDS: [NodeKind; 5] = [
    NodeKind::Class,
    NodeKind::Struct,
    NodeKind::Union,
    NodeKind::Enum,
    NodeKind::TypeAlias,
];

/// Whether `n` is a C or C++ declaration of one of the type kinds (fork `isCFamily` and `TYPE_KINDS`).
pub fn is_cpp_type(n: &Node) -> bool {
    matches!(n.language, Language::C | Language::Cpp) && TYPE_KINDS.contains(&n.kind)
}
