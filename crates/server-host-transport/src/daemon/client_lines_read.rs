//! `ClientLines` reads through its line buffer.

use super::client_lines::ClientLines;
use std::io::{BufRead, Read};

impl Read for ClientLines {
    fn read(&mut self, output: &mut [u8]) -> std::io::Result<usize> {
        if output.is_empty() {
            return Ok(0);
        }
        let count = Read::read(&mut self.fill_buf()?, output)?;
        self.consume(count);
        Ok(count)
    }
}
