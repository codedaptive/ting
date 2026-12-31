// codechi:test zut
use super::spawn_read;
use std::sync::mpsc;
use std::time::Duration;

#[test]
fn deadline_spawn_read() {
    assert_eq!(spawn_read(|| 42).recv_timeout(Duration::from_secs(5)).unwrap(), 42);
    let (tx, rx) = mpsc::channel();
    let receiver = spawn_read(move || { let _ = rx.recv_timeout(Duration::from_secs(30)); 9 });
    drop(receiver);
    tx.send(()).unwrap();
}
