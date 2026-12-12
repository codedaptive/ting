// codechi:test rit
use super::{reach_server, ReachFailure};
use crate::daemon::Daemon;
use crate::daemon::ServerPaths;
use crate::engine::Engine;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::ToolRegistry;
use ::shared::test_repo::TempDir;
use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;

const LINE: &str = "{\"ccting_client\":1,\"control\":1,\"pid\":5,\"hostPid\":null}";

fn engine() -> Engine {
    Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
}

fn never_start(_: &ServerPaths) -> std::io::Result<()> {
    panic!("started a second server")
}

fn failure(state: &Path, ours: &str, allow: bool, may_start: bool) -> (ReachFailure, Vec<bool>) {
    let (send, asked) = mpsc::channel();
    let replace = move |answered: bool| -> bool {
        send.send(answered).unwrap();
        allow
    };
    let refuse = |_: &ServerPaths| -> std::io::Result<()> { Err(std::io::Error::other("no binary")) };
    let start: fn(&ServerPaths) -> std::io::Result<()> = if may_start { refuse } else { never_start };
    let Err(failure) = reach_server(state, ours, LINE, replace, start, Duration::from_secs(30)) else {
        panic!("connected");
    };
    (failure, asked.try_iter().collect())
}

mod integration {
    use super::*;

    #[test]
    fn no_answer_names_the_budget_and_log() {
        let tmp = TempDir::new("reach-timeout");
        let result = reach_server(&tmp.path, "7.0.0", LINE, |_| true, |_| Ok(()), Duration::from_millis(40));
        let Err(ReachFailure::NoAnswer { log_file, waited }) = result else {
            panic!("expected no answer, got {result:?}");
        };
        assert_eq!(waited, Duration::from_millis(40));
        assert_eq!(log_file, tmp.join("server.log"));
    }

    #[test]
    fn a_search_that_ends_without_a_connection_says_what_it_found() {
        let _measurements = ::repo_state::measurement_test_lock();
        let tmp = TempDir::new("reach-running");
        let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
        let daemon = Daemon::start(&paths, engine(), "7.0.0", None).unwrap();
        let (newer, asked) = failure(&tmp.path, "6.0.0", true, false);
        assert!(
            matches!(&newer, ReachFailure::OtherVersion { socket, theirs, ours }
                if socket == &paths.sockets[0] && theirs == "7.0.0" && ours == "6.0.0"),
            "newer: {newer:?}"
        );
        assert_eq!(asked, Vec::<bool>::new(), "a newer server is never offered for replacement");
        let (kept, asked) = failure(&tmp.path, "8.0.0", false, false);
        assert!(
            matches!(&kept, ReachFailure::StartRefused { state_dir, older: Some(theirs), ours }
                if state_dir == &tmp.path && theirs == "7.0.0" && ours == "8.0.0"),
            "older kept: {kept:?}"
        );
        assert_eq!(kept.to_string(), "a ccting 7.0.0 server is running for this state dir; this is 8.0.0; stop it with ccting daemon --stop");
        assert_eq!(asked, vec![true], "older kept");
        daemon.stop();

        let state = tmp.join("state");
        let (refused, asked) = failure(&state, "7.0.0", false, false);
        assert!(
            matches!(&refused, ReachFailure::StartRefused { state_dir, older: None, .. } if state_dir == &state),
            "none, refused: {refused:?}"
        );
        assert_eq!(asked, vec![false], "none, refused");
        let (failed, _) = failure(&state, "7.0.0", true, true);
        assert!(
            matches!(&failed, ReachFailure::StartFailed { error } if error.to_string() == "no binary"),
            "start failed: {failed:?}"
        );
    }
}

#[test]
fn held_port_refuses_without_spawning() {
    let tmp = TempDir::new("reach-held");
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    std::fs::write(&paths.http_port_file, "63091").unwrap();
    let held = |port| {
        assert_eq!(port, 63091);
        Err(std::io::ErrorKind::AddrInUse.into())
    };
    for reason in [None, Some("socket denied".into())] {
        let error = super::reach_server::start_if_free(&paths, reason, &held, &never_start).unwrap_err();
        assert!(error.to_string().contains(
            "a Ting server holds port 63091 but this process cannot reach its socket; nothing started"
        ));
    }
}

#[test]
fn denied_socket_or_port_never_spawns() {
    let tmp = TempDir::new("reach-denied");
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    std::fs::write(&paths.http_port_file, "63091").unwrap();
    let denied = &|_| Err(std::io::ErrorKind::PermissionDenied.into());
    let check = super::reach_server::start_if_free;
    let error = check(&paths, None, denied, &never_start).unwrap_err();
    assert!(error.to_string().contains("socket or check port 63091"));
    let blocked = Some("socket denied".into());
    let error = check(&paths, blocked, &|_| Ok(()), &never_start).unwrap_err();
    assert!(error.to_string().contains("socket denied; nothing started"));
}

#[test]
fn absent_socket_and_free_port_start_once() {
    let tmp = TempDir::new("reach-free");
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    for expected in [0, 63091] {
        if expected != 0 {
            std::fs::write(&paths.http_port_file, expected.to_string()).unwrap();
        }
        let starts = std::cell::Cell::new(0);
        let free = |port| {
            assert_eq!(port, expected);
            Ok(())
        };
        let start = |_: &ServerPaths| {
            starts.set(starts.get() + 1);
            Ok(())
        };
        super::reach_server::start_if_free(&paths, None, &free, &start).unwrap();
        assert_eq!(starts.get(), 1);
    }
}
