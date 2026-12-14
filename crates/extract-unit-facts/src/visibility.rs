use super::{Node, Text};
pub(super) fn visible(node: Node, source: Text) -> bool {
    node.named_child(0)
        .is_some_and(|n| n.kind() == "visibility_modifier" && source(n) == "pub")
}

pub(super) fn visible_parents(mut node: Node, source: Text) -> bool {
    while let Some(parent) = node.parent() {
        if parent.kind() == "mod_item" && !visible(parent, source) {
            return false;
        }
        node = parent;
    }
    true
}

pub(super) fn test_only(node: Node, source: Text) -> bool {
    if !matches!(node.kind(), "function_item" | "mod_item" | "impl_item") {
        return false;
    }
    let mut prev = node.prev_named_sibling();
    while let Some(attr) = prev.filter(|n| n.kind() == "attribute_item") {
        let tag: String = source(attr).split_whitespace().collect();
        if matches!(tag.as_str(), "#[test]" | "#[cfg(test)]") {
            return true;
        }
        prev = attr.prev_named_sibling();
    }
    false
}
