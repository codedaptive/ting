// codechi:test zit
use super::capped_hits::CappedHits;
use std::collections::HashMap;

#[test]
fn starts_empty_with_no_hits_seen() {
    let cap = CappedHits::new(HashMap::new(), 2);
    assert!(cap.kept().is_empty());
    assert_eq!(cap.total, 0);
    assert_eq!(cap.peak(), 0);
}
