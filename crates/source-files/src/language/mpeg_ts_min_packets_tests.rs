// codechi:test zut
use super::mpeg_ts_min_packets::MPEG_TS_MIN_PACKETS;

#[test]
fn is_sixteen() {
    assert_eq!(MPEG_TS_MIN_PACKETS, 16);
}
