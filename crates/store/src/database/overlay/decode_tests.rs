// codechi:test zit
use super::decode::decode;
use super::encode::encode;

#[test]
fn decode_splits_depth_and_local_row_id() {
    assert_eq!(decode(1_099_511_627_781), (1, 5));
    assert_eq!(decode(2_199_023_255_559), (2, 7));
    assert_eq!(decode(42), (0, 42));
    assert_eq!(decode(1_099_511_627_775), (0, 1_099_511_627_775));
}

#[test]
fn decode_undoes_encode() {
    for depth in [0, 1, 2, 3, 1000] {
        for local in [1, 2, 99, 1_099_511_627_775] {
            assert_eq!(decode(encode(depth, local)), (depth, local));
        }
    }
}
