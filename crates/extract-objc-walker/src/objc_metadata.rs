//! Objective-C reads return types, class methods and constness; every other flag stays absent, as the fork's
//! `objcExtractor` has no hook for it.

use super::ObjcExtractor;
use ::extract_base::is_js_whitespace;
use ::extract_base::tree_sitter::MetadataHooks;
use ::extract_base::tree_sitter::WalkSource;
use ::extract_preparse::ccpp::is_const_declaration;
use ::tree_sitter::Node;
use extract_objc_names::objc_return_type;

impl MetadataHooks for ObjcExtractor {
    /// A class method's text starts with `+` (`/^\s*\+/`).
    fn is_static_in(&self, node: Node, source: &WalkSource<'_>) -> Option<bool> {
        Some(source.node_text(node).trim_start_matches(is_js_whitespace).starts_with('+'))
    }
    /// `static const NSInteger kMaxRetries = 3;` is a constant, as in C.
    fn is_const_in(&self, node: Node, source: &WalkSource<'_>) -> bool {
        is_const_declaration(node, source)
    }
    fn return_type(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        objc_return_type(node, source)
    }
}
