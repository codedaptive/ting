// codechi:test zit
use super::*;
use ::shared::NodeKind;
#[test]
fn only_definition_starts_strictly_in_the_hole_count() {
    let n = |name: &str, kind: NodeKind, start_line| ElidedSymbolRef {
        name: name.into(),
        kind: kind.to_string(),
        start_line,
    };
    let hits = symbols_between_ranges(
        &[
            n("left", NodeKind::Method, 20),
            n("inside", NodeKind::Method, 30),
            n("import", NodeKind::Import, 35),
            n("right", NodeKind::Method, 60),
        ],
        20,
        60,
    );
    assert_eq!(
        hits.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(),
        ["inside"]
    );
}
