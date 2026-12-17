// codechi:test zut
use super::word_ending_at::word_ending_at;

#[test]
fn reads_the_identifier_back_from_its_last_char() {
    // 4fdda779 callback-synthesizer.ts:2543-2548.
    assert_eq!(word_ending_at("const {", 4), "const");
    assert_eq!(word_ending_at("a.foo(", 4), "foo");
    assert_eq!(word_ending_at("x", 0), "x");
}

#[test]
fn a_position_before_the_code_reads_nothing() {
    // 4fdda779 callback-synthesizer.ts:2547: `code.slice(-1, 0)` is empty.
    assert_eq!(word_ending_at("ab", -1), "");
}
