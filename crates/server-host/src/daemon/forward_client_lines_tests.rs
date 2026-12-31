// codechi:test zit
use super::forward_client_lines::forward_client_lines;
use crate::maintenance::LastCall;
#[cfg(unix)]
use crate::maintenance::MaintenanceClock;
use std::io::{self, BufReader, Read};
#[cfg(unix)]
use std::io::{BufRead, Cursor, Write};
#[cfg(unix)]
use std::os::unix::net::UnixStream;
#[cfg(unix)]
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Arc};
use std::time::Duration;
#[cfg(unix)]
use std::time::Instant;

// A hang guard, not a timing budget: server threads may be delayed under load.
const HANG_GUARD: Duration = Duration::from_secs(60);

mod integration {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn zit_unread_queued_line_is_stamped_on_arrival() {
        let (mut client, server) = UnixStream::pair().unwrap();
        let last = Arc::new(LastCall::new(1));
        let now = Arc::new(AtomicU64::new(10));
        let (tick, ticks) = mpsc::channel();
        let clock: MaintenanceClock = {
            let now = now.clone();
            Arc::new(move || { let value = now.load(Ordering::SeqCst); tick.send(value).unwrap(); value })
        };
        let (lines, reader) = forward_client_lines(BufReader::new(server), last.clone(), clock);
        client.write_all(b"A\n").unwrap();
        let (read, received) = mpsc::channel();
        std::thread::spawn(move || {
            let mut lines = lines;
            let mut first = Vec::new();
            lines.read_until(b'\n', &mut first).unwrap();
            assert!(read.send((first, lines)).is_ok());
        });
        let (first, mut lines) = received.recv_timeout(HANG_GUARD).unwrap();
        assert_eq!(first, b"A\n");
        assert_eq!(last.at(), 10);
        assert_eq!(ticks.recv_timeout(HANG_GUARD).unwrap(), 10);
        now.store(20, Ordering::SeqCst);
        client.write_all(b"B\n").unwrap();
        assert_eq!(ticks.recv_timeout(HANG_GUARD).unwrap(), 20);
        let deadline = Instant::now() + HANG_GUARD;
        while last.at() < 20 && Instant::now() < deadline { std::thread::yield_now(); }
        assert_eq!(last.at(), 20, "B must be stamped before the consumer reads it");
        let (read, received) = mpsc::channel();
        std::thread::spawn(move || {
            let mut second = Vec::new();
            lines.read_until(b'\n', &mut second).unwrap();
            read.send(second).unwrap();
        });
        assert_eq!(received.recv_timeout(HANG_GUARD).unwrap(), b"B\n");
        client.shutdown(std::net::Shutdown::Write).unwrap();
        let (joined, done) = mpsc::channel();
        std::thread::spawn(move || { reader.join().unwrap(); joined.send(()).unwrap(); });
        done.recv_timeout(HANG_GUARD).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn zit_put_back_non_utf8_and_final_unterminated_line_pass_through() {
        let (mut client, server) = UnixStream::pair().unwrap();
        client.write_all(b"\xff\nlast\xfe").unwrap();
        client.shutdown(std::net::Shutdown::Write).unwrap();
        let input = BufReader::new(Cursor::new(b"put-back\n".to_vec()).chain(BufReader::new(server)));
        let clock: MaintenanceClock = Arc::new(|| 42);
        let last = Arc::new(LastCall::new(0));
        let (mut lines, reader) = forward_client_lines(input, last.clone(), clock);
        let (read, received) = mpsc::channel();
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            lines.read_to_end(&mut bytes).unwrap();
            read.send(bytes).unwrap();
        });
        assert_eq!(received.recv_timeout(HANG_GUARD).unwrap(), b"put-back\n\xff\nlast\xfe");
        assert_eq!(last.at(), 42);
        let (joined, done) = mpsc::channel();
        std::thread::spawn(move || { reader.join().unwrap(); joined.send(()).unwrap(); });
        done.recv_timeout(HANG_GUARD).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn zit_shutdown_wakes_blocked_producer_and_consumer() {
        let (client, server) = UnixStream::pair().unwrap();
        let (mut lines, reader) = forward_client_lines(
            BufReader::new(server), Arc::new(LastCall::new(0)), Arc::new(|| 1),
        );
        let (ready, started) = mpsc::channel();
        let (finished, done) = mpsc::channel();
        std::thread::spawn(move || {
            ready.send(()).unwrap();
            let mut bytes = Vec::new();
            finished.send(lines.read_to_end(&mut bytes).map(|_| bytes)).unwrap();
        });
        started.recv_timeout(HANG_GUARD).unwrap();
        client.shutdown(std::net::Shutdown::Both).unwrap();
        assert!(done.recv_timeout(HANG_GUARD).unwrap().unwrap().is_empty());
        let (joined, reader_done) = mpsc::channel();
        std::thread::spawn(move || { reader.join().unwrap(); joined.send(()).unwrap(); });
        reader_done.recv_timeout(HANG_GUARD).unwrap();
    }

    struct FailingRead;
    impl Read for FailingRead {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::new(io::ErrorKind::InvalidData, "broken input"))
        }
    }

    #[test]
    fn zit_read_error_is_forwarded_to_the_consumer() {
        let (mut lines, reader) = forward_client_lines(
            BufReader::new(FailingRead), Arc::new(LastCall::new(0)), Arc::new(|| 1),
        );
        let (read, received) = mpsc::channel();
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            read.send(lines.read_to_end(&mut bytes).unwrap_err().kind()).unwrap();
        });
        assert_eq!(received.recv_timeout(HANG_GUARD).unwrap(), io::ErrorKind::InvalidData);
        let (joined, done) = mpsc::channel();
        std::thread::spawn(move || { reader.join().unwrap(); joined.send(()).unwrap(); });
        done.recv_timeout(HANG_GUARD).unwrap();
    }
}
