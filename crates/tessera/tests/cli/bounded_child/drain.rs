// codechi:test rit
use super::{Buffer, Worker};
use std::io::{self, ErrorKind, Read};
use std::thread;

pub(super) fn drain(mut pipe: impl Read + Send + 'static, buffer: Buffer) -> io::Result<Worker> {
    thread::Builder::new().spawn(move || {
        let mut chunk = [0; 8192];
        loop {
            match pipe.read(&mut chunk) {
                Ok(0) => return Ok(()),
                Ok(n) => buffer.lock().unwrap().extend_from_slice(&chunk[..n]),
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            }
        }
    })
}
