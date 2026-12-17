// codechi:test zut
use super::arm_startup_alarm;
use std::io::{BufRead, Cursor};

#[test]
fn the_input_reads_as_the_one_it_wraps() {
    let input = arm_startup_alarm(Cursor::new("a\nb\n"), None, || {});
    let lines: Vec<String> = input.lines().map(Result::unwrap).collect();
    assert_eq!(lines, vec!["a", "b"]);
}
