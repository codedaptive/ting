//! `is_cpp_class`: whether a node is a C or C++ class, struct or union.

use shared_model::{Language, Node, NodeKind};

/// Whether `n` is a C or C++ class, struct or union (fork `isCFamily`, cpp-type-aliases.ts:174, and `CLASS_KINDS`, :33).
pub fn is_cpp_class(n: &Node) -> bool {
    matches!(n.language, Language::C | Language::Cpp)
        && matches!(n.kind, NodeKind::Class | NodeKind::Struct | NodeKind::Union)
}
