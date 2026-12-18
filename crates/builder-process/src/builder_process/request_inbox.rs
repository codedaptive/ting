use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use super::idle_remaining;

#[derive(Default)]
pub(super) struct RequestInbox {
    since: Option<Instant>,
    lines: Option<Sender<String>>,
    serving: Vec<Receiver<()>>,
}

impl RequestInbox {
    pub(super) fn forward(&mut self, line: String, start: impl FnOnce(Receiver<String>, Sender<()>)) -> bool {
        let lines = self.lines.get_or_insert_with(|| {
            let (lines, inbox) = mpsc::channel();
            let (served, done) = mpsc::channel();
            self.serving.push(done);
            start(inbox, served);
            lines
        });
        lines.send(line).is_ok()
    }

    pub(super) fn remaining(&mut self, idle: bool, now: Instant, limit: Duration, wait: Duration) -> Option<Duration> {
        let left = idle_remaining(&mut self.since, idle, now, limit)?;
        if !left.is_zero() {
            return Some(left);
        }
        self.lines = None;
        while let Some(done) = self.serving.last() {
            if done.recv_timeout(wait) == Err(RecvTimeoutError::Timeout) {
                return None;
            }
            self.serving.pop();
        }
        Some(Duration::ZERO)
    }

    pub(super) fn close(self) -> Vec<Receiver<()>> {
        self.serving
    }
}
