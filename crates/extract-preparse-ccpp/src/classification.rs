use ::extract_base::tree_sitter::WalkSource;
use ::tree_sitter::Node;

/// A constructor prototype in a class body (`Widget(int size);`), which carries its parameters as the signature even
/// when its body is in another file (c-cpp.ts `isCppConstructorDeclaration` at 4fdda779).
pub(super) fn is_cpp_constructor_declaration(node: Node, source: &WalkSource<'_>) -> bool {
    if node.kind() != "declaration" || node.child_by_field_name("type").is_some() {
        return false;
    }
    let Some(owner) = node.parent().and_then(|parent| parent.parent()) else {
        return false;
    };
    if !matches!(owner.kind(), "class_specifier" | "struct_specifier" | "union_specifier") {
        return false;
    }
    let text = |n: Node| source.node_text(n);
    let Some(declarator) = node.child_by_field_name("declarator").filter(|d| d.kind() == "function_declarator") else {
        return false;
    };
    // Both sides absent compare equal, as the fork's `undefined === undefined` does.
    declarator.child_by_field_name("declarator").map(text) == owner.child_by_field_name("name").map(text)
}

/// Recognize a C++ `field_declaration` with a declarator that unwraps to a `function_declarator` and a direct
/// `number_literal` child reading `0`, as in `virtual int read(int key) = 0;`. A default argument's `0` sits inside
/// a parameter. The `virtual` keyword is not checked (c-cpp.ts `isCppPureVirtualMethodDecl` at 4fdda779).
pub(super) fn is_cpp_pure_virtual_method_decl(node: Node, source: &WalkSource<'_>) -> bool {
    if node.kind() != "field_declaration" {
        return false;
    }
    let Some(mut declarator) = node.child_by_field_name("declarator") else {
        return false;
    };
    while matches!(declarator.kind(), "pointer_declarator" | "reference_declarator") {
        let Some(inner) = declarator.child_by_field_name("declarator").or_else(|| declarator.named_child(0)) else {
            return false;
        };
        declarator = inner;
    }
    declarator.kind() == "function_declarator"
        && node
            .named_children(&mut node.walk())
            .any(|child| child.kind() == "number_literal" && source.node_text(child) == "0")
}

/// `class MACRO Name { … }` misparses to a `function_definition` whose type is a bodiless class or struct specifier
/// and whose declarator is no `function_declarator`; the class body is unrecoverable, so the node is dropped
/// (c-cpp.ts `isMacroMisparsedTypeDecl` at 4fdda779).
pub(super) fn is_macro_misparsed_type_decl(node: Node) -> bool {
    let Some(ty) = node.child_by_field_name("type") else {
        return false;
    };
    if !matches!(ty.kind(), "class_specifier" | "struct_specifier")
        || ty.named_children(&mut ty.walk()).any(|c| c.kind() == "field_declaration_list")
    {
        return false;
    }
    node.child_by_field_name("declarator").is_none_or(|d| d.kind() != "function_declarator")
}
