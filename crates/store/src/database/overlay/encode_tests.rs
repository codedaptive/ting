// codechi:test zut
use super::encode::encode;

#[test]
fn encode_puts_the_depth_above_forty_bits() {
    assert_eq!(encode(1, 5), 1_099_511_627_781);
    assert_eq!(encode(2, 7), 2_199_023_255_559);
    assert_eq!(encode(0, 42), 42);
}
