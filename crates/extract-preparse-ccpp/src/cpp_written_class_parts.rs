//! The `::` segments of a C++ class, struct or union name written with a scope, the scope's template arguments
//! dropped: `SkipList`, `Node` for `struct SkipList<Key, Comparator>::Node` (c-cpp.ts `cppWrittenClassParts` at
//! 4fdda779). None for a plain name and for a specialization, which would stand in for its template.

use ::extract_base::cppmacro::methods::heads::strip_cpp_template_args;
use ::tree_sitter::Node;
use ::extract_base::tree_sitter::WalkSource;

pub(super) fn cpp_written_class_parts(node: Node, source: &WalkSource<'_>) -> Option<Vec<String>> {
    if !matches!(node.kind(), "class_specifier" | "struct_specifier" | "union_specifier") {
        return None;
    }
    let written = node.child_by_field_name("name").filter(|n| n.kind() == "qualified_identifier")?;
    let mut innermost = Some(written);
    while let Some(current) = innermost.filter(|n| n.kind() == "qualified_identifier") {
        innermost = current.child_by_field_name("name");
    }
    if innermost?.kind() != "type_identifier" {
        return None;
    }
    let parts: Vec<String> = strip_cpp_template_args(source.node_text(written))
        .split("::")
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty())
        .collect();
    let identifiers = parts.iter().all(|p| {
        p.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
            && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    });
    (!parts.is_empty() && identifiers).then_some(parts)
}
