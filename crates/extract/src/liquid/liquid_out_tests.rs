// codechi:test zut
use super::LiquidOut;
use ::kernel::ids::NodeIdAllocator;
use ::shared::ExtractionResult;

#[test]
fn holds_the_file_s_state_and_its_result() {
    let units: Vec<u16> = "x".encode_utf16().collect();
    let out = LiquidOut {
        file_path: "a.liquid",
        units: &units,
        starts: vec![0],
        file_id: "file:1".into(),
        now: 7,
        ids: NodeIdAllocator::default(),
        result: ExtractionResult::default(),
    };
    assert_eq!((out.file_path, out.units.len(), out.starts.as_slice(), out.now), ("a.liquid", 1, [0].as_slice(), 7));
    assert!(out.result.nodes.is_empty());
}
