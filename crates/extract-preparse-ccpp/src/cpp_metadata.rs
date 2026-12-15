//! C++ signatures, access, abstractness and return types (c-cpp.ts `cppExtractor` at 4fdda779).

use super::extract_cpp_return_type::extract_cpp_return_type;
use super::classification::is_cpp_constructor_declaration;
use super::classification::is_cpp_pure_virtual_method_decl;
use super::recover_cpp_macro_defined_name::recover_cpp_macro_defined_name;
use super::CppExtractor;
use ::extract_base::tree_sitter::MetadataHooks;
use ::shared_model::Visibility;
use ::tree_sitter::Node;
use ::extract_base::tree_sitter::WalkSource;

impl MetadataHooks for CppExtractor {
    /// A constructor's parameter list, `;`-terminated for a prototype, so a local `T obj(args)` can match an
    /// overload by arity. A macro-defined definition's "parameters" are macro arguments: none.
    fn signature(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        let callable = node.kind() == "function_definition" || is_cpp_constructor_declaration(node, source);
        if !callable || node.child_by_field_name("type").is_some() || recover_cpp_macro_defined_name(node, source).is_some() {
            return None;
        }
        let parameters = node.child_by_field_name("declarator")?.child_by_field_name("parameters")?;
        let terminator = if node.kind() == "declaration" { ";" } else { "" };
        Some(format!("{}{terminator}", source.node_text(parameters)))
    }
    /// The first access specifier among the parent's children that names an access decides, wherever the node
    /// stands among them, as the fork reads it.
    fn visibility_in(&self, node: Node, source: &WalkSource<'_>) -> Option<Visibility> {
        let parent = node.parent()?;
        let mut cursor = parent.walk();
        let found = parent.children(&mut cursor).filter(|c| c.kind() == "access_specifier").find_map(|specifier| {
            let text = source.node_text(specifier);
            [("public", Visibility::Public), ("private", Visibility::Private), ("protected", Visibility::Protected)]
                .into_iter()
                .find_map(|(word, visibility)| text.contains(word).then_some(visibility))
        });
        found
    }
    fn is_abstract_in(&self, node: Node, source: &WalkSource<'_>) -> bool {
        is_cpp_pure_virtual_method_decl(node, source)
    }
    fn return_type(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        extract_cpp_return_type(node, source)
    }
}
