//! CFScript symbol metadata (cfscript.ts `getVisibility`, `getSignature`).

use super::CfscriptExtractor;
use ::extract_base::tree_sitter::MetadataHooks;
use ::extract_base::tree_sitter::WalkSource;
use ::shared::Visibility;
use ::tree_sitter::Node;

impl MetadataHooks for CfscriptExtractor {
    /// The parameter list as written.
    fn signature(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        node.child_by_field_name("parameters").map(|p| source.node_text(p).to_string())
    }
    /// A function's CFML access modifier: `public`, `private`, `package` (internal) or `remote` (public). The first
    /// `access_type` child with one of those words decides.
    fn visibility_in(&self, node: Node, source: &WalkSource<'_>) -> Option<Visibility> {
        let mut cursor = node.walk();
        let modifiers: Vec<Node> = node.children(&mut cursor).filter(|c| c.kind() == "access_type").collect();
        modifiers.into_iter().find_map(|m| match source.node_text(m) {
            "public" | "remote" => Some(Visibility::Public),
            "private" => Some(Visibility::Private),
            "package" => Some(Visibility::Internal),
            _ => None,
        })
    }
}
