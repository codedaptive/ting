//! Lua's symbol metadata, fork 4fdda779 languages/lua.ts:86-89.

use super::LuaExtractor;
use ::tree_sitter::Node;
use crate::context::MetadataHooks;
use crate::positions::WalkSource;

impl MetadataHooks for LuaExtractor {
    /// The text of `node`'s `parameters` field, parentheses included; None when it has none.
    fn signature(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        node.child_by_field_name("parameters")
            .map(|params| source.node_text(params).to_string())
    }
}
