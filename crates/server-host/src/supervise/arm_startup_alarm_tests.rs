// codechi:test zut
use super::arm_startup_alarm;
use std::io::{BufRead, BufReader, Cursor};
use std::sync::mpsc::channel;
use std::time::Duration;

#[test]
fn a_session_that_never_hears_a_byte_is_abandoned() {
    let (fired, heard) = channel();
    let (reader, _writer) = std::io::pipe().unwrap();
    let _input = arm_startup_alarm(
        BufReader::new(reader),
        Some(Duration::from_millis(30)),
        move || {
            fired.send(()).unwrap();
        },
    );
    assert!(heard.recv_timeout(Duration::from_secs(5)).is_ok());
}

#[test]
fn the_first_byte_disarms_it_for_good() {
    let (fired, heard) = channel();
    let mut input = arm_startup_alarm(
        Cursor::new("{}\n"),
        Some(Duration::from_millis(100)),
        move || {
            let _ = fired.send(());
        },
    );
    let mut line = String::new();
    input.read_line(&mut line).unwrap();
    assert!(heard.recv_timeout(Duration::from_millis(400)).is_err());
}

#[test]
fn no_timeout_arms_nothing() {
    let (fired, heard) = channel();
    let _input = arm_startup_alarm(Cursor::new(""), None, move || {
        let _ = fired.send(());
    });
    assert!(heard.recv_timeout(Duration::from_millis(100)).is_err());
}
