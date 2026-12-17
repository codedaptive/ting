// codechi:test zut
use super::enclosing_opener::enclosing_opener;

#[test]
fn finds_the_opener_past_balanced_brackets() {
    // 4fdda779 callback-synthesizer.ts:2518-2530: from `c` in `f(a, [b], c)`, the `[b]` is balanced.
    assert_eq!(enclosing_opener("f(a, [b], c)", 10), 1);
}

#[test]
fn no_opener_is_minus_one() {
    assert_eq!(enclosing_opener("abc", 2), -1);
}

#[test]
fn the_walk_reads_ten_thousand_bytes_back() {
    // 4fdda779 callback-synthesizer.ts:2366, 2521: `PATTERN_REACH = 10_000`, `i >= from - PATTERN_REACH`.
    let near = format!("{{{}", " ".repeat(10_000));
    assert_eq!(enclosing_opener(&near, 10_000), 0);
    let far = format!("{{{}", " ".repeat(10_001));
    assert_eq!(enclosing_opener(&far, 10_001), -1);
}
