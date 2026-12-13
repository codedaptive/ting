//! Dynamic bracket keys cannot name Lua callables.

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

pub(crate) fn lua_static_field_name<'a>(node: Node, bracketed: bool, source: WalkSource<'a>) -> &'a str {
    match node.kind() {
        "identifier" if !bracketed => source.node_text(node).trim(),
        "string" => node
            .named_children(&mut node.walk())
            .find(|n| n.kind() == "string_content")
            .map_or("", |n| source.node_text(n).trim()),
        _ => "",
    }
}
