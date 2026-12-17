// codechi:test rit
use super::builder_test_support::{indexed_repo, service, OtherProcess, LONG};
use super::caught_up::caught_up;
use super::hold_root::hold_root;
use super::{BuilderFreshness, BuilderPush, BuilderToServer};
use ::host_lock::writer::read_writer_lock;
use ::host_lock::writer::WRITER_LOCK_FILE;

fn pushes(sent: &[BuilderToServer]) -> Vec<BuilderFreshness> {
    sent.iter()
        .filter_map(|message| match message {
            BuilderToServer::Push(BuilderPush::Freshness { state, .. }) => Some(state.clone()),
            _ => None,
        })
        .collect()
}

mod integration {
    use super::*;

    #[test]
    fn rit_the_thread_pushes_a_held_roots_state_and_takes_over_once_another_writer_is_gone() {
        let root = indexed_repo("poll-holds-repo");
        let (service, recorded) = service("poll-holds");
        let key = root.to_string_lossy().into_owned();
        let other = OtherProcess::start();
        other.holds(&root, WRITER_LOCK_FILE);
        hold_root(&service.shared, &root, None);
        assert!(recorded.sent.wait_for_within(LONG, |sent| pushes(sent).iter().any(|s| s.root == key && !s.watching)));
        drop(other);
        assert!(recorded.jobs.wait_for_within(LONG, |lines| lines.iter().any(|l| l.ends_with(&format!("job end catch-up {key} ok")))));
        caught_up(&service.shared, &key, None);
        assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE).map(|w| w.pid), Some(std::process::id()));
        assert!(recorded.sent.wait_for_within(LONG, |sent| pushes(sent).iter().any(|s| s.root == key && s.watching)));
    }
}
