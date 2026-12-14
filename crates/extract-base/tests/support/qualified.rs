use shared_model::{ExtractionResult, Node};

pub fn node<'a>(result: &'a ExtractionResult, name: &str) -> &'a Node {
    result
        .nodes
        .iter()
        .find(|n| n.qualified_name == name)
        .unwrap_or_else(|| panic!("missing {name}: {:?}", result.nodes))
}
