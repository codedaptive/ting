//! An extension function's receiver type, `fun Type.method()` (kotlin.ts:476-496 at 4fdda779, getReceiverType):
//! the `user_type` before the `.`; reaching the name or the parameters first means there is none.

use ::tree_sitter::Node;
use ::extract_base::tree_sitter::WalkSource;

pub(super) fn kotlin_receiver_type(node: Node, source: &WalkSource<'_>) -> Option<String> {
    let mut user_type = None;
    for child in node.children(&mut node.walk()) {
        match child.kind() {
            "user_type" => user_type = Some(child),
            "." => {
                if let Some(receiver) = user_type {
                    let id = receiver
                        .named_children(&mut receiver.walk())
                        .find(|c| c.kind() == "type_identifier")
                        .unwrap_or(receiver);
                    return Some(source.node_text(id).to_string());
                }
            }
            "simple_identifier" | "function_value_parameters" => break,
            _ => {}
        }
    }
    None
}
