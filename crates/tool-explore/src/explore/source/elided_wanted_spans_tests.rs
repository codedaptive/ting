// codechi:test zit
use super::*;
use ::shared::NodeKind;
#[test]
fn invalid_ranges_are_never_a_completeness_claim() {
    let w = ExploreWantedSpan {
        name: "f".into(),
        kind: NodeKind::Function.to_string(),
        start: 0,
        end: 0,
        importance: 1.0,
        spine: false,
        qualified_name: None,
    };
    assert!(elided_wanted_spans(&[w], &[]).is_empty());
}
