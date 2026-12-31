// codechi:test zit
use super::arm_startup_alarm;
use std::io::{BufRead, Cursor};

#[test]
fn fill_buf_and_consume_pass_through() {
    let mut input = arm_startup_alarm(Cursor::new("xy"), None, || {});
    assert_eq!(input.fill_buf().unwrap(), b"xy");
    input.consume(1);
    assert_eq!(input.fill_buf().unwrap(), b"y");
}
