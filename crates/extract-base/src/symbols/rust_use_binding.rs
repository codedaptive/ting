//! Same-file use trees bind explicit leaves and aliases, never wildcards.

use crate::symbols::rust_type_path;
use ::tree_sitter::Node;
use crate::positions::WalkSource;

pub(super) fn rust_use_binding(node: Node, name: &str, source: &WalkSource<'_>) -> Option<Vec<String>> {
    let mut pending = vec![(node, Vec::new())];
    while let Some((node, prefix)) = pending.pop() {
        match node.kind() {
            "identifier" | "scoped_identifier" | "self" => {
                let full = extend(prefix, rust_type_path(Some(node), source));
                if full.last().is_some_and(|last| last == name) {
                    return Some(full);
                }
            }
            "use_as_clause" => {
                if node
                    .child_by_field_name("alias")
                    .is_some_and(|alias| source.node_text(alias) == name)
                {
                    return Some(extend(prefix, rust_type_path(node.child_by_field_name("path"), source)));
                }
            }
            "scoped_use_list" => {
                if let Some(list) = node.child_by_field_name("list") {
                    pending.push((list, extend(prefix, rust_type_path(node.child_by_field_name("path"), source))));
                }
            }
            "use_list" => {
                let children: Vec<Node> = node.named_children(&mut node.walk()).collect();
                pending.extend(children.into_iter().rev().map(|child| (child, prefix.clone())));
            }
            _ => {}
        }
    }
    None
}

fn extend(mut prefix: Vec<String>, mut tail: Vec<String>) -> Vec<String> {
    if !prefix.is_empty() && tail.first().is_some_and(|part| part == "self") {
        tail.remove(0);
    }
    prefix.extend(tail);
    prefix
}
