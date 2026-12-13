//! getSignature, fork 4fdda779 languages/luau.ts:26-35.

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

/// The parameters' text, then `: <return type>` when the named child after the parameters is not the body
/// (`(opts: Opts): boolean`); None when `node` has no parameters.
pub(crate) fn luau_signature(node: Node, source: &WalkSource<'_>) -> Option<String> {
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
