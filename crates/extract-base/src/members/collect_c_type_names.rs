//! The type names under a C or C++ type node, in source order (c-cpp.ts `collectCTypeNames` and
//! `collectTemplateArguments` at 4fdda779).

use crate::members::{CTypeName, C_CLASS_LIKE_SPECIFIERS};
use ::tree_sitter::Node;
use crate::cppmacro::strip_cpp_template_args;
use crate::positions::WalkSource;
use regex::Regex;
use std::collections::HashSet;
use std::sync::LazyLock;

/// A type the program computes (`decltype(x)`, `auto`), which names no declaration.
const COMPUTED_TYPE_SPECIFIERS: [&str; 2] = ["decltype", "placeholder_type_specifier"];

/// Exclude standard-library names to avoid references to compiler and library types instead of project types.
static C_STANDARD_TYPE_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:(?:::\s*)?std\s*::|(?:_Bool|_Complex|wchar_t|char(?:8|16|32)_t|u?intmax_t|u?int_(?:least|fast)[0-9]+_t|max_align_t|nullptr_t)$)",
    )
    .unwrap_or_else(|err| panic!("invalid C standard type regex: {err}"))
});

/// The recursion follows one declaration's AST, as the fork's does; the stack guard bounds it.
pub(super) fn collect_c_type_names<'t>(
    node: Node<'t>,
    own: &HashSet<String>,
    source: &WalkSource<'_>,
    names: &mut Vec<CTypeName<'t>>,
) {
    stack_guard!();
    if COMPUTED_TYPE_SPECIFIERS.contains(&node.kind()) {
        return;
    }
    if matches!(node.kind(), "type_identifier" | "qualified_identifier" | "template_type") {
        let name = strip_cpp_template_args(source.node_text(node)).trim().to_string();
        if !name.is_empty() && !own.contains(&name) && !C_STANDARD_TYPE_NAME.is_match(&name) {
            names.push(CTypeName { name, node });
        }
        collect_template_arguments(node, own, source, names);
        return;
    }
    let tag = C_CLASS_LIKE_SPECIFIERS
        .contains(&node.kind())
        .then(|| node.child_by_field_name("name"))
        .flatten();
    match tag {
        Some(tag) => collect_c_type_names(tag, own, source, names),
        None => {
            for child in node.named_children(&mut node.walk()) {
                collect_c_type_names(child, own, source, names);
            }
        }
    }
}

/// The types the template arguments of a written name name, wherever in the name they are.
fn collect_template_arguments<'t>(
    node: Node<'t>,
    own: &HashSet<String>,
    source: &WalkSource<'_>,
    names: &mut Vec<CTypeName<'t>>,
) {
    stack_guard!();
    for child in node.named_children(&mut node.walk()) {
        match child.kind() {
            "template_argument_list" => collect_c_type_names(child, own, source, names),
            "qualified_identifier" | "template_type" => collect_template_arguments(child, own, source, names),
            _ => {}
        }
    }
}
