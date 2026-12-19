// codechi:test zut
use super::ReachFailure;
use std::time::Duration;

#[test]
fn each_failure_reads_as_one_sentence_naming_what_was_found() {
    let rows: [(ReachFailure, &str); 10] = [
        (
            ReachFailure::NoSocketPath { state_dir: "/s".into() },
            "cannot reach or start the Ting server: the state directory /s cannot be read, so it names no \
             socket to connect to.",
        ),
        (
            ReachFailure::StateDirNotCreated { state_dir: "/s".into(), error: std::io::Error::other("denied") },
            "cannot reach or start the Ting server: the state directory /s cannot be created (denied).",
        ),
        (
            ReachFailure::OtherVersion { socket: "/s/server.sock".into(), theirs: "9.0.0".into(), ours: "1.0.0".into() },
            "a ccting 9.0.0 server is running for this state dir; this is 1.0.0; stop it with ccting daemon --stop",
        ),
        (
            ReachFailure::OlderAfterStart { socket: "/s/server.sock".into(), theirs: "0.9.0".into(), ours: "1.0.0".into() },
            "a ccting 0.9.0 server is running for this state dir; this is 1.0.0; stop it with ccting daemon --stop",
        ),
        (
            ReachFailure::StartRefused { state_dir: "/s".into(), older: Some("0.8.0".into()), ours: "1.0.0".into() },
            "a ccting 0.8.0 server is running for this state dir; this is 1.0.0; stop it with ccting daemon --stop",
        ),
        (
            ReachFailure::StartRefused { state_dir: "/s".into(), older: None, ours: "1.0.0".into() },
            "cannot reach or start the Ting server: no server answered in /s, and starting one was not allowed.",
        ),
        (
            ReachFailure::PortHeldByOther { port: 63091 },
            "cannot reach or start the Ting server: port 63091 is held by a process that does not answer as a \
             Ting server; nothing started.",
        ),
        (
            ReachFailure::StartFailed { error: std::io::Error::other("no binary") },
            "cannot reach or start the Ting server: starting it failed (no binary).",
        ),
        (
            ReachFailure::NoAnswer { log_file: "/s/server.log".into(), waited: Duration::from_secs(30) },
            "cannot reach or start the Ting server: it was started but did not answer within 30 seconds; its \
             log is /s/server.log.",
        ),
        (
            ReachFailure::NoAnswer { log_file: "/t/server.log".into(), waited: Duration::from_secs(2) },
            "cannot reach or start the Ting server: it was started but did not answer within 2 seconds; its \
             log is /t/server.log.",
        ),
    ];
    for (failure, expected) in rows {
        assert_eq!(failure.to_string(), expected, "{failure:?}");
    }
}
