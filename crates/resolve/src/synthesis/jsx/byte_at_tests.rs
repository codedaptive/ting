// codechi:test zut
use super::byte_at::byte_at;

#[test]
fn reads_the_byte_inside_the_code() {
    assert_eq!(byte_at("ab", 0), Some(b'a'));
    assert_eq!(byte_at("ab", 1), Some(b'b'));
}

#[test]
fn past_either_end_is_none() {
    // 4fdda779 callback-synthesizer.ts:2439: `code[at - 1] ?? ''`, undefined before the start and past the end.
    assert_eq!(byte_at("ab", 2), None);
    assert_eq!(byte_at("ab", -1), None);
}
