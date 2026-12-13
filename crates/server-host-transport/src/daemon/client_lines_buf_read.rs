//! `ClientLines` hands out one forwarded line at a time.

use super::client_lines::ClientLines;
use std::io::BufRead;

impl BufRead for ClientLines {
    /// Returns the rest of the current line, waiting for the next one when it is used up.
    fn fill_buf(&mut self) -> std::io::Result<&[u8]> {
        if self.consumed >= self.chunk.len() {
            match self.lines.recv() {
                Ok(line) => self.chunk = line?,
                Err(_) => self.chunk.clear(),
            }
            self.consumed = 0;
        }
        Ok(&self.chunk[self.consumed..])
    }

    fn consume(&mut self, amount: usize) {
        self.consumed = (self.consumed + amount).min(self.chunk.len());
    }
}
