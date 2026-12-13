use std::collections::HashMap;
use tool_support_hits::{CappedHits, RawHit};

#[test]
fn buffer_never_exceeds_twice_the_cap() {
    let mut cap = CappedHits::new(HashMap::new(), 3);
    for line in 1..101 {
        cap.add(RawHit { path: "a".into(), line, text: "hit".into(), cut_surrogate: None, column: None });
    }
    assert_eq!(cap.peak(), 6);
    assert_eq!(cap.kept().len(), 3);
    assert_eq!(cap.total, 100);
}
