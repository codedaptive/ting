// codechi:test zut
use super::mpeg_ts_packet_size::MPEG_TS_PACKET_SIZE;

#[test]
fn is_188_bytes() {
    assert_eq!(MPEG_TS_PACKET_SIZE, 188);
}
