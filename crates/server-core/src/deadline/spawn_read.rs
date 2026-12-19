use std::sync::mpsc::{channel, Receiver};

pub fn spawn_read<T: Send + 'static>(read: impl FnOnce() -> T + Send + 'static) -> Receiver<T> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let _ = tx.send(read());
    });
    rx
}
