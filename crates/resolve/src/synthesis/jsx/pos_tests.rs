// codechi:test zut
use super::pos::pos;

#[test]
fn a_byte_offset_is_the_same_position() {
    // 4fdda779 callback-synthesizer.ts:2518-2553: the walks read offsets as plain numbers.
    assert_eq!(pos(0), 0);
    assert_eq!(pos(42), 42);
}

#[test]
fn an_offset_past_the_signed_range_saturates() {
    assert_eq!(pos(usize::MAX), isize::MAX);
}
