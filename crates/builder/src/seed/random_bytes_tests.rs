// codechi:test zut
//! Tests of `random_bytes`: unit cases.

use super::random_bytes::random_bytes;

#[test]
fn s124_random_draws_have_requested_length_and_differ() {
    let first = random_bytes::<32>().unwrap();
    let second = random_bytes::<32>().unwrap();
    assert_ne!(first, second);
}
