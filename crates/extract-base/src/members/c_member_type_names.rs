//! The type names a C or C++ class, struct or union's members are declared with, in source order
//! (c-cpp.ts `cMemberTypeNames` at 4fdda779). A name inside an unnamed member is the holder's; a member function's
//! return type counts but not its parameters; builtins, `std` types (not their template arguments), the class's own
//! name, computed types and nested definitions that declare no member are skipped.

use crate::members::{collect_c_type_names, collect_declarator_type_names, inner_declarator, CTypeName, C_CLASS_LIKE_SPECIFIERS};
use ::tree_sitter::Node;
use crate::cppmacro::strip_cpp_template_args;
use crate::positions::WalkSource;
use std::collections::HashSet;

/// Conditional compilation a class body can hold members in.
const MEMBER_CONDITIONALS: [&str; 5] = [
    "preproc_if",
    "preproc_ifdef",
    "preproc_else",
    "preproc_elif",
    "preproc_elifdef",
];

/// `own_name` is what the index calls the class, which a typedef may decide; its tag is skipped too.
pub(crate) fn c_member_type_names<'t>(specifier: Node<'t>, own_name: &str, source: &WalkSource<'_>) -> Vec<CTypeName<'t>> {
    let mut names = Vec::new();
    let mut own = HashSet::from([own_name.to_string()]);
    if let Some(tag) = specifier.child_by_field_name("name") {
        own.insert(strip_cpp_template_args(source.node_text(tag)));
    }
    if let Some(body) = specifier.child_by_field_name("body") {
        collect_member_type_names(body, &own, source, &mut names);
    }
    names
}

fn collect_member_type_names<'t>(list: Node<'t>, own: &HashSet<String>, source: &WalkSource<'_>, names: &mut Vec<CTypeName<'t>>) {
    stack_guard!();
    for child in list.named_children(&mut list.walk()) {
        if MEMBER_CONDITIONALS.contains(&child.kind()) {
            collect_member_type_names(child, own, source, names);
            continue;
        }
        if child.kind() != "field_declaration" {
            continue;
        }
        let Some(ty) = child.child_by_field_name("type") else {
            continue;
        };
        let declarators: Vec<Node> = child.children_by_field_name("declarator", &mut child.walk()).collect();
        let unnamed_body = (C_CLASS_LIKE_SPECIFIERS.contains(&ty.kind()) && ty.child_by_field_name("name").is_none())
            .then(|| ty.child_by_field_name("body"))
            .flatten();
        if let Some(body) = unnamed_body {
            collect_member_type_names(body, own, source, names);
        } else if !declarators.is_empty() {
            collect_c_type_names(ty, own, source, names);
        }
        for declarator in declarators.into_iter().filter(|d| !declares_member_function(*d)) {
            collect_declarator_type_names(declarator, own, source, names);
        }
    }
}

/// A member function (`Status Get(int);`, `Foo* Make();`), not data, which may be a pointer to a function
/// (`void (*cb)(int);`) whose function declarator wraps a parenthesized one.
fn declares_member_function(declarator: Node) -> bool {
    let mut d = Some(declarator);
    while let Some(current) = d.filter(|n| matches!(n.kind(), "pointer_declarator" | "reference_declarator")) {
        d = inner_declarator(current);
    }
    d.is_some_and(|d| {
        d.kind() == "function_declarator"
            && d.child_by_field_name("declarator").map(|n| n.kind()) != Some("parenthesized_declarator")
    })
}
