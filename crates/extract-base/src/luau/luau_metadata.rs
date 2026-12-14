//! Luau's symbol metadata, fork 4fdda779 languages/luau.ts:23 (isExported) and 26-35 (getSignature).

use super::luau_is_exported::luau_is_exported;
use super::LuauExtractor;
use ::tree_sitter::Node;
use crate::context::MetadataHooks;
use crate::positions::WalkSource;

impl MetadataHooks for LuauExtractor {
    /// The parameters' text, then `: <return type>` when the named child after the parameters is not the body
    /// (`(opts: Opts): boolean`); None when `node` has no parameters.
    fn signature(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        let params = node.child_by_field_name("parameters")?;
        let text = |n: Node| source.node_text(n);
        let mut cursor = node.walk();
        let mut kids = node.named_children(&mut cursor);
        let ret = kids
            .find(|c| source.start_byte(*c) == source.start_byte(params))
            .and_then(|_| kids.next());
        Some(match ret.filter(|r| r.kind() != "block") {
            Some(ret) => format!("{}: {}", text(params), text(ret)),
            None => text(params).to_string(),
        })
    }
    fn is_exported(&self, node: Node, source: &WalkSource<'_>) -> Option<bool> {
        Some(luau_is_exported(node, source))
    }
}
