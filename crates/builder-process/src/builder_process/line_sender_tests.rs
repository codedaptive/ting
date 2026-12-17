// codechi:test rit
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};

use super::line_sender::line_sender;
use super::process_event::ProcessEvent;
use ::builder::BuilderPush;
use ::builder::BuilderToServer;

#[derive(Clone, Default)]
struct Shared(Arc<Mutex<Vec<u8>>>);

impl Write for Shared {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn each_message_is_one_json_line() {
    let out = Shared::default();
    let (events, heard) = mpsc::channel();
    let send = line_sender(out.clone(), events);
    send(&BuilderToServer::Push(BuilderPush::Ready { pid: 7 }));
    send(&BuilderToServer::Push(BuilderPush::Released { root: "/r".into(), folder: None }));
    let text = String::from_utf8(out.0.lock().unwrap().clone()).unwrap();
    assert_eq!(text, "{\"op\":\"ready\",\"pid\":7}\n{\"op\":\"released\",\"root\":\"/r\"}\n");
    assert!(heard.try_recv().is_err(), "nothing failed");
}

struct Broken(Arc<AtomicUsize>);

impl Write for Broken {
    fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Err(std::io::Error::from(std::io::ErrorKind::BrokenPipe))
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_failed_write_is_closed_once_and_later_messages_are_dropped() {
    let writes = Arc::new(AtomicUsize::new(0));
    let (events, heard) = mpsc::channel();
    let send = line_sender(Broken(writes.clone()), events);
    for _ in 0..3 {
        send(&BuilderToServer::Push(BuilderPush::Ready { pid: 1 }));
    }
    assert_eq!(heard.try_iter().collect::<Vec<_>>(), vec![ProcessEvent::Closed]);
    assert_eq!(writes.load(Ordering::SeqCst), 1, "no write after the pipe broke");
}
