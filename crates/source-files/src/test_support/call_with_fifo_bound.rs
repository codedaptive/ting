use std::fs::OpenOptions;
use std::os::unix::fs::OpenOptionsExt;
use std::panic::resume_unwind;
use std::path::Path;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

pub fn call_with_fifo_bound<T: Send + 'static>(fifo: &Path, call: impl FnOnce() -> T + Send + 'static) -> T {
    let (sender, receiver) = mpsc::channel();
    let worker = thread::spawn(move || {
        let _ = sender.send(call());
    });
    match receiver.recv_timeout(Duration::from_secs(10)) {
        Ok(value) => value,
        Err(RecvTimeoutError::Disconnected) => resume_unwind(worker.join().unwrap_err()),
        Err(RecvTimeoutError::Timeout) => {
            let both_ends = OpenOptions::new().read(true).write(true).custom_flags(libc::O_NONBLOCK).open(fifo);
            let _ = receiver.recv_timeout(Duration::from_secs(1));
            drop(both_ends);
            panic!("the call did not return within 10 s with a FIFO at {}", fifo.display());
        }
    }
}
