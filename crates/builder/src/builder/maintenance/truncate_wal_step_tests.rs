// codechi:test zit
mod integration {
    use super::super::super::builder_test_support::default_key;
    use super::super::super::builder_test_support::{idle_shared, indexed_repo, service_with};
    use super::super::super::caught_up::caught_up;
    use super::super::super::hold_root::hold_root;
    use super::super::super::root_key::root_key;
    use super::super::truncate_wal_step::truncate_wal_step;
    use super::super::StepOutcome;

    #[test]
    fn an_unheld_root_is_a_failed_step_naming_it() {
        let (shared, _) = idle_shared("truncate-unheld");
        assert_eq!(
            truncate_wal_step(&shared, "/x/r", None),
            StepOutcome::Failed("/x/r is not held for writing by the index builder".into())
        );
    }

    #[test]
    fn rit_a_held_owned_caught_up_root_is_checkpointed() {
        let repo = indexed_repo("truncate-held-repo");
        let (service, _) = service_with("truncate-held", |_| {});
        let key = root_key(&repo);
        hold_root(&service.shared, &repo, None);
        caught_up(&service.shared, &key, None);
        assert_eq!(truncate_wal_step(&service.shared, &key, None), StepOutcome::Done("TRUNCATE checkpoint ran".into()));
    }

    #[test]
    fn a_released_hold_is_a_failed_step_naming_its_root() {
        let repo = indexed_repo("truncate-closed-repo");
        let (service, _) = service_with("truncate-closed", |_| {});
        let key = root_key(&repo);
        hold_root(&service.shared, &repo, None);
        caught_up(&service.shared, &key, None);
        service.shared.lock().holds.get_mut(&default_key(&key)).unwrap().closed = true;
        assert_eq!(
            truncate_wal_step(&service.shared, &key, None),
            StepOutcome::Failed(format!("{key} is not held for writing by the index builder"))
        );
        // Reopen it: stop's teardown waits out a closed hold as one already being released, and nothing else here
        // removes it, so the guard's teardown wait would never end.
        service.shared.lock().holds.get_mut(&default_key(&key)).unwrap().closed = false;
    }

    #[test]
    fn a_hold_another_process_owns_is_a_failed_step_naming_its_root() {
        let repo = indexed_repo("truncate-not-owner-repo");
        let (service, _) = service_with("truncate-not-owner", |_| {});
        let key = root_key(&repo);
        hold_root(&service.shared, &repo, None);
        caught_up(&service.shared, &key, None);
        service.shared.lock().holds.get_mut(&default_key(&key)).unwrap().owner = false;
        assert_eq!(
            truncate_wal_step(&service.shared, &key, None),
            StepOutcome::Failed(format!("{key} is not held for writing by the index builder"))
        );
    }
}
