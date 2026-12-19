use super::Deadline;
use std::sync::mpsc::{Receiver, TryRecvError};

impl Deadline {
    pub fn wait_for<T>(&self, rx: &Receiver<T>) -> Option<T> {
        match rx.try_recv() {
            Ok(value) => Some(value),
            Err(TryRecvError::Disconnected) => None,
            Err(TryRecvError::Empty) => match self.remaining() {
                Some(left) => rx.recv_timeout(left).ok(),
                None => rx.recv().ok(),
            },
        }
    }
}
