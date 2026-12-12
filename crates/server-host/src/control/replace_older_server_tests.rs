use super::replace_older_server::shutdown_grace;
use super::test_server::{start, write_lock};
use super::{replace_older_server, OlderServer};
use crate::daemon::ServerPaths;
use ::shared::test_pids::dead_pid;
use ::shared::test_repo::TempDir;
use std::cell::RefCell;
use std::time::Duration;

const BUDGET: Duration = Duration::from_secs(30);

fn silent(_: &str) {}

#[test]
fn no_server_dead_or_absent_clears_the_way() {
    let tmp = TempDir::new("replace-none");
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    let notices = RefCell::new(Vec::<String>::new());
    let sink = |line: &str| notices.borrow_mut().push(line.to_string());
    assert_eq!(
        replace_older_server(&paths, "2.0.0", false, BUDGET, &sink),
        OlderServer::NoServer
    );
    write_lock(&paths, dead_pid(), "1.0.0");
    assert_eq!(
        replace_older_server(&paths, "2.0.0", true, BUDGET, &sink),
        OlderServer::NoServer
    );
    assert!(notices.borrow().is_empty(), "{:?}", notices.borrow());
}

#[test]
fn a_server_not_older_or_not_proven_is_kept() {
    let _measurements = ::repo_state::measurement_test_lock();
    let tmp = TempDir::new("replace-kept");
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    let daemon = start(&paths, "2.0.0");
    assert_eq!(
        replace_older_server(&paths, "2.0.0", true, BUDGET, &silent),
        OlderServer::Kept
    );
    daemon.stop();
    write_lock(&paths, std::process::id(), "1.0.0");
    for (answered, expected) in [(true, 1), (false, 0)] {
        let notices = RefCell::new(Vec::<String>::new());
        let sink = |line: &str| notices.borrow_mut().push(line.to_string());
        assert_eq!(
            replace_older_server(&paths, "2.0.0", answered, BUDGET, &sink),
            OlderServer::Kept,
            "answered {answered}"
        );
        let notices = notices.into_inner();
        assert_eq!(notices.len(), expected, "answered {answered}: {notices:?}");
        assert!(
            notices.iter().all(|n| n.contains("could not verify")),
            "{notices:?}"
        );
    }
}

#[test]
fn shutdown_grace_cannot_exceed_the_remaining_reach_budget() {
    for (remaining, expected) in [(2, 2), (30, 5)] {
        assert_eq!(shutdown_grace(Duration::from_secs(remaining)), Duration::from_secs(expected));
    }
}
