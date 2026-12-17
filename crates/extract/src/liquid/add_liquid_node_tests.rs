// codechi:test zit
use super::{add_liquid_node, LiquidOut};
use ::kernel::ids::node_id;
use ::kernel::ids::NodeIdAllocator;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;

fn out(units: &[u16]) -> LiquidOut<'_> {
    LiquidOut {
        file_path: "a.liquid",
        units,
        starts: vec![0],
        file_id: "file:f".into(),
        now: 7,
        ids: NodeIdAllocator::default(),
        result: ExtractionResult::default(),
    }
}

#[test]
fn adds_a_contained_liquid_node_on_one_line() {
    let mut out = out(&[]);
    let at = add_liquid_node(&mut out, NodeKind::Component, "render:x", "x", "a.liquid::render:x".into(), (3, 4));
    let node = &out.result.nodes[at];
    assert_eq!(node.id, node_id("a.liquid", "component", "render:x", 3));
    assert_eq!((node.name.as_str(), node.qualified_name.as_str(), node.language), ("x", "a.liquid::render:x", Language::Liquid));
    assert_eq!((node.start_line, node.end_line, node.start_column, node.end_column, node.updated_at), (3, 3, 4, 4, 7));
    let edge = &out.result.edges[0];
    assert_eq!((edge.source.as_str(), edge.target.as_str(), edge.kind), ("file:f", node.id.as_str(), EdgeKind::Contains));
}

#[test]
fn a_second_node_with_the_same_id_parts_gets_its_column() {
    let mut out = out(&[]);
    add_liquid_node(&mut out, NodeKind::Variable, "v", "v", "a.liquid::v".into(), (1, 0));
    let second = add_liquid_node(&mut out, NodeKind::Variable, "v", "v", "a.liquid::v".into(), (1, 9));
    assert_eq!(out.result.nodes[second].id, format!("{}:9", node_id("a.liquid", "variable", "v", 1)));
}
