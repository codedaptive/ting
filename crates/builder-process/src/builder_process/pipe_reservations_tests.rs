// codechi:test zut
use super::pipe_reservations::PipeReservations;
use ::builder::WorkerReservations;
use std::sync::{mpsc, Mutex};

#[test]
fn fit() {
    for (reply, expected) in [(Some(true), true), (Some(false), false), (None, false)] {
        let (tx, rx) = mpsc::channel();
        if let Some(value) = reply {
            tx.send(value).unwrap();
        }
        drop(tx);
        let pipe = PipeReservations { output: Mutex::new(Vec::new()), answers: Mutex::new(rx) };
        assert_eq!(pipe.fit("j", 9, 7), expected, "{reply:?}");
        assert_eq!(pipe.output.into_inner().unwrap(), b"{\"type\":\"reserve\",\"estimate\":9,\"available\":7}\n");
    }
}

#[test]
fn release() {
    let pipe = PipeReservations { output: Mutex::new(Vec::new()), answers: Mutex::new(mpsc::channel().1) };
    pipe.release("j");
    assert_eq!(pipe.output.into_inner().unwrap(), b"{\"type\":\"release\"}\n");
}
