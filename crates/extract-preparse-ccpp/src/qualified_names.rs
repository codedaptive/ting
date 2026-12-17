use extract_base_positions::WalkSource;
use ::tree_sitter::Node;
use std::collections::VecDeque;
use shared_text::trim_js_whitespace as js_trimmed;

/// A C++ definition's trimmed name, using a template function's name child when present to omit its arguments
/// (c-cpp.ts `cppDefinedName` at 4fdda779).
pub(super) fn cpp_defined_name(name: Node, source: &WalkSource<'_>) -> String {
    let own = (name.kind() == "template_function").then(|| name.child_by_field_name("name")).flatten();
    js_trimmed(source.node_text(own.unwrap_or(name))).to_string()
}

/// The name a C++ `qualified_identifier` ends in, past its scopes (c-cpp.ts `cppQualifiedIdName` at 4fdda779);
/// none when the tree lacks one.
pub(super) fn cpp_qualified_id_name(qid: Node) -> Option<Node> {
    let mut name = Some(qid);
    while let Some(current) = name.filter(|n| n.kind() == "qualified_identifier") {
        name = current.child_by_field_name("name");
    }
    name
}

/// The parts of a function declarator that hold types or expressions, never its name.
const DECLARATOR_NON_NAME_PARTS: [&str; 5] =
    ["parameter_list", "trailing_return_type", "noexcept", "throw_specifier", "requires_clause"];

pub(super) fn find_declarator_qualified_id(declarator: Node) -> Option<Node> {
    let mut queue = VecDeque::from([declarator]);
    while let Some(current) = queue.pop_front() {
        if current.kind() == "qualified_identifier" {
            return Some(current);
        }
        queue.extend(
            current
                .named_children(&mut current.walk())
                .filter(|child| !DECLARATOR_NON_NAME_PARTS.contains(&child.kind())),
        );
    }
    None
}

/// The function an explicit specialization defines, without its template arguments: `Swap` for
/// `template <> void Swap<Foo>(Foo& a, Foo& b)` (c-cpp.ts `cppSpecializedFunctionName` at 4fdda779).
pub(super) fn cpp_specialized_function_name(node: Node, source: &WalkSource<'_>) -> Option<String> {
    if node.kind() != "function_definition" {
        return None;
    }
    let mut declarator = node.child_by_field_name("declarator");
    while let Some(current) = declarator.filter(|d| matches!(d.kind(), "pointer_declarator" | "reference_declarator")) {
        declarator = current.child_by_field_name("declarator").or_else(|| current.named_child(0));
    }
    let inner = declarator
        .filter(|d| d.kind() == "function_declarator")?
        .child_by_field_name("declarator")
        .filter(|d| d.kind() == "template_function")?;
    Some(cpp_defined_name(inner, source))
}
