//! Luau's symbol metadata, fork 4fdda779 languages/luau.ts:23 (isExported) and 26-35 (getSignature).

use super::luau_is_exported::luau_is_exported;
use super::luau_signature::luau_signature;
use super::LuauExtractor;
use ::tree_sitter::Node;
use extract_base_context::MetadataHooks;
use extract_base_positions::WalkSource;

impl MetadataHooks for LuauExtractor {
    fn signature(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        luau_signature(node, source)
    }
    fn is_exported(&self, node: Node, source: &WalkSource<'_>) -> Option<bool> {
        Some(luau_is_exported(node, source))
    }
}
