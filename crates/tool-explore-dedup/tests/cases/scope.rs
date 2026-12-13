use tool_explore_dedup::{explore_dedup_requested, with_explore_dedup};
#[test]
fn overrides_are_thread_local_and_restored_when_a_body_panics() {
    with_explore_dedup(Some("yes".as_ref()), || {
        let result = std::panic::catch_unwind(|| {
            with_explore_dedup(None, || {
                assert!(!explore_dedup_requested());
                panic!("interrupted");
            })
        });
        assert!(result.is_err());
        assert!(explore_dedup_requested());
        std::thread::spawn(|| with_explore_dedup(Some("0".as_ref()), || assert!(!explore_dedup_requested())))
            .join()
            .unwrap();
        assert!(explore_dedup_requested());
    });
}
