// codechi:test zut
use super::matching_closer::matching_closer;

#[test]
fn finds_the_closer_past_nested_brackets() {
    // 4fdda779 callback-synthesizer.ts:2532-2541.
    assert_eq!(matching_closer("(a[b]{c})", 0), 8);
}

#[test]
fn an_unclosed_bracket_is_minus_one() {
    assert_eq!(matching_closer("(a", 0), -1);
}

#[test]
fn the_walk_reads_ten_thousand_bytes_on() {
    // 4fdda779 callback-synthesizer.ts:2366, 2535: `i < open + PATTERN_REACH`, `PATTERN_REACH = 10_000`.
    let near = format!("({})", " ".repeat(9_998));
    assert_eq!(matching_closer(&near, 0), 9_999);
    let far = format!("({})", " ".repeat(9_999));
    assert_eq!(matching_closer(&far, 0), -1);
}
