// codechi:test zit
use super::capped_hits_compare::capped_hits_compare;
use super::RawHit;
use std::cmp::Ordering;
use std::collections::HashMap;

#[test]
fn comparator_orders_rank_then_line_then_utf16_path_then_arrival() {
    let hit = |path: &str, line, arrival| {
        (
            RawHit {
                path: path.into(),
                line,
                text: String::new(),
                cut_surrogate: None,
                column: None,
            },
            arrival,
        )
    };
    let ranks = HashMap::from([("z".into(), 1), ("a".into(), 2)]);
    assert_eq!(
        capped_hits_compare(&ranks, &hit("z", 9, 0), &hit("a", 1, 0)),
        Ordering::Less
    );
    let ranks = HashMap::new();
    assert_eq!(
        capped_hits_compare(&ranks, &hit("😀", 1, 0), &hit("\u{e000}", 1, 0)),
        Ordering::Less
    );
    assert_eq!(
        capped_hits_compare(&ranks, &hit("a", 1, 0), &hit("a", 1, 1)),
        Ordering::Less
    );
}
