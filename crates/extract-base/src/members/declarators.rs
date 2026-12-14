use crate::members::{collect_c_type_names, collect_declarator_type_names};
use ::tree_sitter::Node;
use crate::positions::WalkSource;
use std::collections::HashSet;

/// C and C++ specifiers that define a class-like type, or an enum, when they carry a body (c-cpp.ts:47 at 4fdda779;
/// C has no `class_specifier`).
pub const C_CLASS_LIKE_SPECIFIERS: [&str; 4] = ["class_specifier", "struct_specifier", "union_specifier", "enum_specifier"];

/// The name as references carry it, and the node it is read at.
pub(crate) struct CTypeName<'tree> {
    pub name: String,
    pub node: Node<'tree>,
}

/// A declarator's next part: a field where the grammar gives one, the first named child where it doesn't
/// (c-cpp.ts `innerDeclarator` at 4fdda779).
pub(crate) fn inner_declarator(declarator: Node) -> Option<Node> {
    declarator
        .child_by_field_name("declarator")
        .or_else(|| declarator.named_child(0))
}

/// An unnamed member of another class-like type (`struct S { union { … } u; };`), whose names are the holder's
/// (c-cpp.ts `isUnnamedMemberType` at 4fdda779).
pub(crate) fn is_unnamed_member_type(specifier: Node) -> bool {
    specifier.child_by_field_name("name").is_none()
        && specifier.parent().is_some_and(|parent| parent.kind() == "field_declaration")
}

/// The type names a C or C++ alias is declared with: `redisObject` in `typedef struct redisObject robj;`, `Foo` in
/// `using Foos = std::vector<Foo>;` (c-cpp.ts `cAliasTypeNames` at 4fdda779). The alias's own name is skipped, so
/// `typedef struct dict dict;` names no other type.
pub(crate) fn c_alias_type_names<'t>(alias: Node<'t>, own_name: &str, source: &WalkSource<'_>) -> Vec<CTypeName<'t>> {
    let mut names = Vec::new();
    let own = HashSet::from([own_name.to_string()]);
    if let Some(ty) = alias.child_by_field_name("type") {
        collect_c_type_names(ty, &own, source, &mut names);
    }
    for declarator in alias.children_by_field_name("declarator", &mut alias.walk()) {
        collect_declarator_type_names(declarator, &own, source, &mut names);
    }
    names
}
