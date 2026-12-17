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
use std::sync::Mutex;

const LINE: &str = "{\"ccting_client\":1,\"control\":1,\"pid\":5,\"hostPid\":null}";

fn engine() -> Engine {
    Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
}

fn never_start(_: &ServerPaths) -> std::io::Result<()> {
    panic!("started a second server")
}

/// The failure of a search in `state` for `ours`, and what `replace_older` was asked: it answers `allow`;
/// `start` fails with "no binary" when `may_start`, and panics otherwise.
fn failure(state: &Path, ours: &str, allow: bool, may_start: bool) -> (ReachFailure, Vec<bool>) {
    let asked = Mutex::new(Vec::new());
    let replace = |answered: bool| -> bool {
        asked.lock().unwrap().push(answered);
        allow
    };
    let refuse = |_: &ServerPaths| -> std::io::Result<()> { Err(std::io::Error::other("no binary")) };
    let start: &dyn Fn(&ServerPaths) -> std::io::Result<()> = if may_start { &refuse } else { &never_start };
    let Err(failure) = reach_server(state, ours, LINE, &replace, start) else {
        panic!("connected");
    };
    (failure, asked.into_inner().unwrap())
}

mod integration {
    use super::*;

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
            matches!(&kept, ReachFailure::StartRefused { state_dir, older_answered: true } if state_dir == &tmp.path),
            "older kept: {kept:?}"
        );
        assert_eq!(asked, vec![true], "older kept");
        daemon.stop();

        let state = tmp.join("state");
        let (refused, asked) = failure(&state, "7.0.0", false, false);
        assert!(
            matches!(&refused, ReachFailure::StartRefused { state_dir, older_answered: false } if state_dir == &state),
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
