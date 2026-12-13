use ::extract_base::tree_sitter::C_CLASS_LIKE_SPECIFIERS;
use ::extract_base::tree_sitter::WalkSource;
use ::shared::NodeKind;
use ::tree_sitter::Node;

/// The `declaration` a class, struct, union or enum is defined in the type of (`struct Foo { … } foo;`), or none for
/// one written on its own, in a typedef or in a member's type (c-cpp.ts `definingDeclaration` at 4fdda779).
pub fn defining_declaration(node: Node) -> Option<Node> {
    if !C_CLASS_LIKE_SPECIFIERS.contains(&node.kind()) || node.child_by_field_name("body").is_none() {
        return None;
    }
    node.parent().filter(|parent| {
        parent.kind() == "declaration" && parent.child_by_field_name("type").map(|ty| ty.id()) == Some(node.id())
    })
}

/// A C declaration is a constant when a direct `type_qualifier` child reads `const`; a qualifier inside a pointer
/// declarator (`char *const p`) is not checked (c-cpp.ts `isConstDeclaration` at 4fdda779).
pub fn is_const_declaration(node: Node, source: &WalkSource<'_>) -> bool {
    node.named_children(&mut node.walk())
        .any(|child| child.kind() == "type_qualifier" && source.node_text(child) == "const")
}

/// Name an unnamed type after the first identifiable declarator in its defining declaration: the anonymous type in
/// `static struct { … } SPT;` has no tag to use as its name (c-cpp.ts `unnamedTypeVariableName` at 4fdda779).
pub fn unnamed_type_variable_name(node: Node, source: &WalkSource<'_>) -> Option<String> {
    if node.child_by_field_name("name").is_some() {
        return None;
    }
    let declaration = defining_declaration(node)?;
    let mut cursor = declaration.walk();
    let identifier = declaration
        .children_by_field_name("declarator", &mut cursor)
        .find_map(c_declarator_identifier)?;
    Some(source.node_text(identifier).to_string())
}

/// Inspect at most twelve nodes, matching the fork's bound on declarator traversal.
const MAX_WRAPPERS: usize = 12;

pub(super) fn c_declarator_identifier(node: Node) -> Option<Node> {
    let mut current = node;
    for _ in 0..MAX_WRAPPERS {
        match current.kind() {
            "identifier" => return Some(current),
            "init_declarator" | "pointer_declarator" | "array_declarator" | "parenthesized_declarator" => {
                current = current.child_by_field_name("declarator")?;
            }
            _ => return None,
        }
    }
    None
}

/// `typedef enum { … } name;`, `typedef struct { … } name;` and `typedef union { … } name;` become the enum, struct
/// or union named after the typedef, so no second `<anonymous>` node mints beside the alias (the C and C++
/// extractors' identical `resolveTypeAliasKind`, c-cpp.ts at 4fdda779).
pub(super) fn c_type_alias_kind(node: Node) -> Option<NodeKind> {
    node.named_children(&mut node.walk()).find_map(|child| {
        child.child_by_field_name("body")?;
        match child.kind() {
            "enum_specifier" => Some(NodeKind::Enum),
            "struct_specifier" => Some(NodeKind::Struct),
            "union_specifier" => Some(NodeKind::Union),
            _ => None,
        }
    })
}
