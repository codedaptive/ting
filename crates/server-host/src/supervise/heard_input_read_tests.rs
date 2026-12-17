// codechi:test zut
use super::arm_startup_alarm;
use std::io::{Cursor, Read};

#[test]
fn read_passes_the_bytes_through() {
    let mut input = arm_startup_alarm(Cursor::new(vec![1u8, 2, 3]), None, || {});
    let mut got = Vec::new();
    input.read_to_end(&mut got).unwrap();
    assert_eq!(got, vec![1, 2, 3]);
}
