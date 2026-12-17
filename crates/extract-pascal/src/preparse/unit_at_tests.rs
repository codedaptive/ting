// codechi:test zut
use super::unit_at::unit_at;

#[test]
fn unit_at_reads_inside_and_gives_zero_outside() {
    let s: Vec<u16> = "ab".encode_utf16().collect();
    assert_eq!(unit_at(&s, 1), 98);
    assert_eq!(unit_at(&s, 2), 0);
    assert_eq!(unit_at(&s, 0usize.wrapping_sub(1)), 0);
}
