// codechi:test zit
use std::io::{Cursor, Read};
use std::sync::mpsc;

use super::process_event::ProcessEvent;
use super::read_lines::read_lines;

fn events_of(input: impl Read) -> Vec<ProcessEvent> {
    let (send, receive) = mpsc::channel();
    read_lines(input, &send);
    drop(send);
    receive.into_iter().collect()
}

#[test]
fn each_line_then_closed_at_the_end() {
    let events = events_of(Cursor::new(b"{\"id\":1}\n{\"id\":2}\nlast".to_vec()));
    assert_eq!(
        events,
        vec![
            ProcessEvent::Line("{\"id\":1}".into()),
            ProcessEvent::Line("{\"id\":2}".into()),
            ProcessEvent::Line("last".into()),
            ProcessEvent::Closed,
        ]
    );
}

#[test]
fn bytes_that_are_not_utf8_are_replaced_and_reading_goes_on() {
    let events = events_of(Cursor::new(b"a\xffb\nnext\n".to_vec()));
    assert_eq!(events, vec![ProcessEvent::Line("a\u{fffd}b".into()), ProcessEvent::Line("next".into()), ProcessEvent::Closed]);
}

struct Failing;

impl Read for Failing {
    fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
        Err(std::io::Error::other("pipe broke"))
    }
}

#[test]
fn a_failed_read_is_the_end_of_the_pipe() {
    assert_eq!(events_of(Failing), vec![ProcessEvent::Closed]);
}
