#![cfg(unix)]
// codechi:test rit

use super::{connect_with_hello, ServerConnect};
use crate::daemon::parse_client_hello_line;
use crate::daemon::ClientHello;
use ::shared::test_repo::TempDir;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::time::Duration;

fn hello() -> ClientHello {
    ClientHello {
        ccting_client: 1,
        pid: 77,
        host_pid: None,
        launch_dir: Some("/r".into()),
        focus: vec![],
        session: String::new(),
        tokens_saved: String::new(),
        tools: String::new(),
    }
}

/// A one-connection server that greets as `version` and returns the first line it then receives.
fn server(path: &std::path::Path, version: &'static str) -> std::thread::JoinHandle<String> {
    let listener = UnixListener::bind(path).unwrap();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        writeln!(
            stream,
            "{{\"ccting\":\"{version}\",\"pid\":1,\"socketPath\":\"/s\",\"protocol\":1}}"
        )
        .unwrap();
        let mut line = String::new();
        let _ = BufReader::new(stream).read_line(&mut line);
        line
    })
}

mod integration {
    use super::*;

    #[test]
    fn a_same_version_server_gets_the_client_hello() {
        let tmp = TempDir::new("connect-ok");
        let path = tmp.join("s.sock");
        let got = server(&path, "1.2.3");
        let ServerConnect::Connected(stream) =
            connect_with_hello(&path, "1.2.3", Duration::from_secs(3), &hello())
        else {
            panic!("not connected");
        };
        drop(stream);
        let peers = parse_client_hello_line(&got.join().unwrap()).unwrap();
        assert_eq!(peers.pid, 77);
    }
}
