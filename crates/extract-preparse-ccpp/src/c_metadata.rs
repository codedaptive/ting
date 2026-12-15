//! C reads only constness and return types; every other flag stays absent, as the fork's `cExtractor` has no hook.

use super::extract_cpp_return_type::extract_cpp_return_type;
use extract_base::c_family::is_const_declaration;
use super::CExtractor;
use ::extract_base::tree_sitter::MetadataHooks;
use ::tree_sitter::Node;
use ::extract_base::tree_sitter::WalkSource;

impl MetadataHooks for CExtractor {
    fn is_const_in(&self, node: Node, source: &WalkSource<'_>) -> bool {
        is_const_declaration(node, source)
    }
    fn return_type(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        extract_cpp_return_type(node, source)
    }
}
