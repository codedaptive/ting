// codechi:test zut
use super::ReachFailure;
use std::time::Duration;

#[test]
fn each_failure_reads_as_one_sentence_naming_what_was_found() {
    let rows: [(ReachFailure, &str); 9] = [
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
            "cannot reach or start the Ting server: a server of version 9.0.0 answers on /s/server.sock, and \
             this is version 1.0.0.",
        ),
        (
            ReachFailure::OlderAfterStart { socket: "/s/server.sock".into(), theirs: "0.9.0".into(), ours: "1.0.0".into() },
            "cannot reach or start the Ting server: an older server, of version 0.9.0, answered on \
             /s/server.sock after this version (1.0.0) started one.",
        ),
        (
            ReachFailure::StartRefused { state_dir: "/s".into(), older_answered: true },
            "cannot reach or start the Ting server: an older server answered in /s and could not be stopped.",
        ),
        (
            ReachFailure::StartRefused { state_dir: "/s".into(), older_answered: false },
            "cannot reach or start the Ting server: no server answered in /s, and starting one was not allowed.",
        ),
        (
            ReachFailure::StartFailed { error: std::io::Error::other("no binary") },
            "cannot reach or start the Ting server: starting it failed (no binary).",
        ),
        (
            ReachFailure::NoAnswer { log_file: "/s/server.log".into(), waited: Duration::from_secs(6) },
            "cannot reach or start the Ting server: it was started but did not answer within 6 seconds; its \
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
