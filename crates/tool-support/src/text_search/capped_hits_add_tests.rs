// codechi:test zit
use super::{capped_hits::CappedHits, raw_hit::RawHit};
use std::collections::HashMap;

#[test]
fn zero_cap_counts_hits_without_retaining_them() {
    let mut cap = CappedHits::new(HashMap::new(), 0);
    cap.add(RawHit {
        path: "a".into(),
        line: 1,
        text: "hit".into(),
        cut_surrogate: None,
        column: None,
    });
    assert_eq!(cap.total, 1);
    assert!(cap.kept().is_empty());
    assert_eq!(cap.peak(), 0);
}
