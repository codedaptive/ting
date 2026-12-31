// codechi:test zit
use std::time::Duration;

use super::builder_test_support::{caught_up_or_hang, indexed_repo, service, service_with};
use super::hold_result::HoldResult;
use super::hold_root::hold_root;
use super::builder_test_support::default_key;

mod integration {
    use super::*;

    #[test]
    fn a_root_not_held_answers_at_once() {
        let (service, recorded) = service("caught-up-unheld");
        caught_up_or_hang(&service.shared, "/nowhere");
        assert!(recorded.jobs.all().is_empty());
    }

    #[test]
    fn rit_a_held_root_answers_once_its_catch_up_ran() {
        let root = indexed_repo("caught-up-repo");
        let (service, recorded) = service_with("caught-up", |o| o.timing.open_wait = Duration::ZERO);
        assert_eq!(hold_root(&service.shared, &root, None), HoldResult::Opening);
        caught_up_or_hang(&service.shared, &root.to_string_lossy());
        assert_eq!(hold_root(&service.shared, &root, None), HoldResult::Held);
        let key = root.to_string_lossy().into_owned();
        assert!(recorded.jobs.all().iter().any(|l| l.ends_with(&format!("job end catch-up {key} ok"))));
        assert!(service.shared.lock().holds[&default_key(&key)].caught_up);
    }
}
