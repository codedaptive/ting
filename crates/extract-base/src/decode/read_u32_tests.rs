// codechi:test zut
use super::read_u32::read_u32;
use ::kernel::buffers::NONE;

#[test]
fn reads_little_endian_at_the_offset() {
    let row = [1, 0, 0, 0, 0x78, 0x56, 0x34, 0x12, 0xff, 0xff, 0xff, 0xff];
    assert_eq!(read_u32(&row, 0), 1);
    assert_eq!(read_u32(&row, 4), 0x1234_5678);
    assert_eq!(read_u32(&row, 8), NONE);
}
