// codechi:test rit
//! Tests for outside_count.
use super::fake_orphans_store_tests::node;
use super::hit_lines::HitLines;
use super::outside_count::outside_count;

#[test]
fn counts_distinct_lines_outside_the_inclusive_own_span() {
    let s = node("a", "run", "function", "a.ts", 2, 4, "typescript");
    let mut hits = HitLines::new();
    hits.entry("run".into()).or_default().insert("a.ts".into(), [1, 2, 4, 5].into_iter().collect());
    hits.entry("run".into()).or_default().insert("b.ts".into(), [2, 4].into_iter().collect());
    hits.entry("other".into()).or_default().insert("b.ts".into(), [1].into_iter().collect());
    assert_eq!(outside_count(&hits, &s), 4);
    assert_eq!(outside_count(&hits, &node("b", "absent", "function", "a.ts", 1, 1, "typescript")), 0);
}
