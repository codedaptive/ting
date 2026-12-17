// codechi:test rit
#![cfg(unix)]

use super::{connect_with_hello_line, ServerConnect};
use ::shared::test_repo::TempDir;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::time::Duration;

const LINE: &str = "{\"ccting_client\":1,\"control\":1,\"pid\":5}";

/// A one-connection server that greets as `version` and returns the first line it then receives.
fn server(path: &std::path::Path, version: &'static str) -> std::thread::JoinHandle<String> {
    let listener = UnixListener::bind(path).unwrap();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        writeln!(stream, "{{\"ccting\":\"{version}\",\"pid\":1,\"socketPath\":\"/s\",\"protocol\":1}}").unwrap();
        let mut line = String::new();
        let _ = BufReader::new(stream).read_line(&mut line);
        line
    })
}

mod integration {
    use super::*;

    #[test]
    fn only_a_same_version_server_is_connected_and_sent_the_line_as_given() {
        // (server version, outcome, the line the server received)
        let rows: [(&'static str, &str, &str); 3] = [
            ("1.2.3", "connected", "{\"ccting_client\":1,\"control\":1,\"pid\":5}\n"),
            ("0.0.1", "older 0.0.1", ""),
            ("9.0.0", "other 9.0.0", ""),
        ];
        for (version, expected, received) in rows {
            let tmp = TempDir::new("connect-line");
            let path = tmp.join("s.sock");
            let got = server(&path, version);
            let outcome = match connect_with_hello_line(&path, "1.2.3", Duration::from_secs(3), LINE) {
                ServerConnect::Connected(_) => "connected".to_string(),
                ServerConnect::OlderVersion(v) => format!("older {v}"),
                ServerConnect::OtherVersion(v) => format!("other {v}"),
                ServerConnect::Unreachable => "unreachable".to_string(),
            };
            assert_eq!(outcome, expected, "{version}");
            assert_eq!(got.join().unwrap(), received, "{version}");
        }
        let tmp = TempDir::new("connect-line-none");
        let missing = connect_with_hello_line(&tmp.join("none.sock"), "1", Duration::from_secs(1), LINE);
        assert!(matches!(missing, ServerConnect::Unreachable));
    }
}
