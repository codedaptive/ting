// codechi:test zit
use super::*;
use ::shared::NodeKind;
use crate::explore::session::ExploreLineRange;
#[test]
fn definition_start_not_body_overlap_decides_elision() {
    let n = ElidedSymbolRef {
        name: "f".into(),
        kind: NodeKind::Function.to_string(),
        start_line: 10,
    };
    assert!(
        symbols_not_in_ranges(&[n.clone()], &[ExploreLineRange { start: 10, end: 10 }]).is_empty()
    );
    assert_eq!(
        symbols_not_in_ranges(&[n.clone()], &[ExploreLineRange { start: 11, end: 12 }]),
        [n]
    );
}
