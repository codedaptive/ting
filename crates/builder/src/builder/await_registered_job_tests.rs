// codechi:test zit
mod integration {
    use super::super::await_registered_job::await_registered_job;
    use super::super::builder_test_support::idle_shared;

    #[test]
    fn zit_await_job_consumes_an_existing_registration_after_unlock() {
        let (shared, _recorded) = idle_shared("await-registered-job");
        shared.lock().waiters.insert("seed".into(), 1);
        shared.lock().outcomes.insert("seed".into(), Ok(None));
        let (state, outcome) = await_registered_job(&shared, shared.lock(), "seed", None, &|_| None);
        assert_eq!(outcome, Ok(None));
        assert!(state.waiters.is_empty());
        assert!(state.outcomes.is_empty());
    }
}
