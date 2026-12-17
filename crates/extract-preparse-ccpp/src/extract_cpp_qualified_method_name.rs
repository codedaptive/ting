//! A C++ definition's name: a macro-defined one's real name, else the last part of the declarator's qualified id
//! (c-cpp.ts `extractCppQualifiedMethodName` at 4fdda779).

use super::qualified_names::cpp_defined_name;
use super::qualified_names::cpp_qualified_id_name;
use super::qualified_names::find_declarator_qualified_id;
use shared_text::trim_js_whitespace as js_trimmed;
use super::recover_cpp_macro_defined_name::recover_cpp_macro_defined_name;
use super::recover_single_arg_macro_defined_name::recover_single_arg_macro_defined_name;
use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

pub(super) fn extract_cpp_qualified_method_name(node: Node, source: &WalkSource<'_>) -> Option<String> {
    if let Some(name) = recover_single_arg_macro_defined_name(node, source)
        .or_else(|| recover_cpp_macro_defined_name(node, source))
    {
        return Some(name);
    }
    let qid = find_declarator_qualified_id(node.child_by_field_name("declarator")?)?;
    if let Some(name) = cpp_qualified_id_name(qid) {
        return Some(cpp_defined_name(name, source));
    }
    js_trimmed(source.node_text(qid))
        .split("::")
        .filter(|part| !part.is_empty())
        .last()
        .map(str::to_string)
}
