// codechi:test zut
use super::MPEG_TS_SNIFF_BYTES;

#[test]
fn is_sixteen_188_byte_packets() {
    assert_eq!(MPEG_TS_SNIFF_BYTES, 3008);
}
