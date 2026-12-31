// codechi:test zit
use super::{capped_hits::CappedHits, raw_hit::RawHit};
use std::collections::HashMap;

#[test]
fn keeps_rank_then_line_then_path_then_arrival_order() {
    let mut cap = CappedHits::new(
        HashMap::from([("a".into(), 0), ("b".into(), 0), ("z".into(), 1)]),
        3,
    );
    for (path, line, text) in [
        ("z", 1, "last"),
        ("b", 1, "b"),
        ("a", 1, "first"),
        ("a", 1, "second"),
        ("a", 2, "later"),
    ] {
        cap.add(RawHit {
            path: path.into(),
            line,
            text: text.into(),
            cut_surrogate: None,
            column: None,
        });
    }
    let kept = cap.kept();
    assert_eq!(
        kept.iter().map(|h| h.text.as_str()).collect::<Vec<_>>(),
        ["first", "second", "b"]
    );
    assert_eq!(cap.total, 5);
}
