// codechi:test rit
use ::source_files::js::line_starts;
use super::{add_variable, LiquidOut, TagOccurrence};
use ::kernel::ids::NodeIdAllocator;
use ::shared::ExtractionResult;
use ::shared::NodeKind;

#[test]
fn a_variable_spans_its_tag_match() {
    let text = "<p>\n  {% assign title = 1 %}";
    let units: Vec<u16> = text.encode_utf16().collect();
    let mut out = LiquidOut {
        file_path: "s.liquid",
        units: &units,
        starts: line_starts(text.as_bytes()),
        file_id: "file:f".into(),
        now: 0,
        ids: NodeIdAllocator::default(),
        result: ExtractionResult::default(),
    };
    let occurrence = TagOccurrence { index: 6, len: 17, groups: vec![Some((9, 15)), Some((16, 21))], text_end: 26 };
    add_variable(&mut out, "title", &occurrence);
    let node = &out.result.nodes[0];
    assert_eq!((node.kind, node.name.as_str(), node.qualified_name.as_str()), (NodeKind::Variable, "title", "s.liquid::title"));
    assert_eq!((node.start_line, node.end_line, node.start_column, node.end_column), (2, 2, 2, 19));
    assert_eq!(out.result.edges.len(), 1);
}
