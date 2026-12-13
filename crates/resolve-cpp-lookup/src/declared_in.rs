//! `declared_in`: what one C++ scope declares under a name.

use crate::cpp_declared::CppDeclared;
use resolve_cpp_templates::is_cpp_class;
use shared_model::{Node, NodeKind};

/// What `scope` (`""` the global one) declares as `name` among `named`, the declarations of that name a lookup sees;
/// None when none of them is `scope`'s (fork `declaredIn`, cpp-type-aliases.ts:348-368). A class wins over the rest
/// of the name's declarations there (`typedef struct Node Node;` declares the struct as well), then an enum.
pub(crate) fn declared_in(scope: &str, name: &str, named: &[Node]) -> Option<CppDeclared> {
    let qualified = match scope {
        "" => name.to_owned(),
        _ => format!("{scope}::{name}"),
    };
    let here: Vec<&Node> = named.iter().filter(|n| n.qualified_name == qualified).collect();
    if here.is_empty() {
        None
    } else if here.iter().any(|n| is_cpp_class(n)) {
        Some(CppDeclared::Class(qualified))
    } else if here.iter().any(|n| n.kind == NodeKind::Enum) {
        Some(CppDeclared::Enum(qualified))
    } else if here.iter().any(|n| n.kind != NodeKind::TypeAlias) {
        Some(CppDeclared::Other)
    } else {
        Some(CppDeclared::Alias(qualified))
    }
}
