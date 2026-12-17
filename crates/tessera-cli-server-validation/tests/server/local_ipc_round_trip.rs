//! The server's local listener and streams exchange lines over the platform transport.

use super::fixture::TempDir;
use ::ccsrv_daemon::{bind_first_usable_socket, ServerPaths};
use ::ccsrv_ipc::listener_ready;
use ::ccsrv_ipc::{local_endpoint, LocalStream};
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::net::Shutdown;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::Duration;

pub(crate) fn local_ipc_round_trip() {
    let tmp = TempDir::new("ipc");
    let state = tmp.path.join("state");
    std::fs::create_dir(&state).unwrap();
    let paths = ServerPaths::for_state_dir(&::server_host_proxy::daemon::TING, &state).unwrap();
    let (listener, bound) = bind_first_usable_socket(&::server_host_proxy::daemon::TING, &paths.sockets).unwrap();

    #[cfg(unix)]
    assert_eq!(bound, state.join("server.sock"));
    #[cfg(windows)]
    {
        let name = bound.to_str().unwrap();
        let suffix = name.strip_prefix(r"\\.\pipe\ccting-server-").unwrap();
        assert_eq!(suffix.len(), 16);
        assert!(suffix.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
    }

    listener.set_nonblocking(true).unwrap();
    let stopping = Arc::new(AtomicBool::new(false));
    let server_stopping = Arc::clone(&stopping);
    let (close_tx, close_rx) = mpsc::channel::<()>();
    let server = std::thread::spawn(move || {
        let mut accepted = 0;
        while !server_stopping.load(Ordering::SeqCst) {
            if !listener_ready(&listener, &server_stopping) {
                continue;
            }
            let (mut stream, _) = match listener.accept() {
                Ok(connection) => connection,
                Err(e) if e.kind() == ErrorKind::WouldBlock => continue,
                Err(e) => panic!("accept: {e}"),
            };
            accepted += 1;
            stream.set_nonblocking(false).unwrap();
            stream.write_all(b"hello\n").unwrap();
            let mut line = String::new();
            BufReader::new(&mut stream).read_line(&mut line).unwrap();
            write!(stream, "{}\n", line.trim_end().to_uppercase()).unwrap();
            close_rx.recv().unwrap();
            stream.shutdown(Shutdown::Both).unwrap();
        }
        assert_eq!(accepted, 2);
        assert!(!listener_ready(&listener, &server_stopping));
    });

    for client_number in 0..2 {
        let client = LocalStream::connect(&bound).unwrap();
        if client_number == 0 {
            assert_eq!(local_endpoint(&client), Some(bound.display().to_string()));
        }
        let mut writer = client.try_clone().unwrap();
        let mut reader = BufReader::new(client);
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        assert_eq!(line, "hello\n", "client {client_number}");
        writer.write_all(b"ping\n").unwrap();
        line.clear();
        reader.read_line(&mut line).unwrap();
        assert_eq!(line, "PING\n", "client {client_number}");

        if client_number == 0 {
            reader.get_ref().set_read_timeout(Some(Duration::from_millis(100))).unwrap();
            let error = reader.read(&mut [0; 1]).unwrap_err();
            assert!(matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut));
            reader.get_ref().set_read_timeout(None).unwrap();
        }
        close_tx.send(()).unwrap();
        assert_eq!(reader.read(&mut [0; 1]).unwrap(), 0);
    }
    stopping.store(true, Ordering::SeqCst);
    server.join().unwrap();
}
