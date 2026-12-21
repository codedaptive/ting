// codechi:test zut
use super::pipe_reservations::PipeReservations;
use ::builder::{WorkerMessage, WorkerReservations};
use std::io::{self, Write};
use std::sync::{mpsc, Mutex};

struct BuilderEnd {
    line: Vec<u8>,
    held: Option<u64>,
    fits: mpsc::Sender<bool>,
}

impl Write for BuilderEnd {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.line.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        match serde_json::from_slice(&self.line)? {
            WorkerMessage::Reserve { estimate, available } => {
                self.held = (estimate <= available).then_some(estimate);
                self.fits.send(self.held.is_some()).unwrap();
            }
            WorkerMessage::Release => self.held = None,
            other => panic!("unexpected message: {other:?}"),
        }
        self.line.clear();
        Ok(())
    }
}

#[test]
fn reservations_contract() {
    let (fits, answers) = mpsc::channel();
    let pipe = PipeReservations {
        output: Mutex::new(BuilderEnd { line: Vec::new(), held: None, fits }),
        answers: Mutex::new(answers),
    };
    ::builder::check_reservations_contract(&pipe, &|| {
        pipe.output.lock().unwrap().held.unwrap_or_default()
    });
}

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
