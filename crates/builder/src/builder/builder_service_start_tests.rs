// codechi:test zit
use super::builder_test_support::{recorded, HANG, LONG};
use super::BuilderService;
use crate::BuilderQueueError;

mod integration {
    use super::*;

    #[test]
    fn one_service_at_a_time_uses_a_state_dir() {
        let recorded = recorded("service-start", LONG);
        let first = BuilderService::start(recorded.options.clone()).unwrap();
        let Err(error) = BuilderService::start(recorded.options.clone()) else {
            panic!("a second service on the same state dir starts")
        };
        assert!(matches!(error, BuilderQueueError::Busy { .. }), "{error:?}");
        first.stop(LONG);
        assert_eq!(first.await_teardown(HANG), Some(2), "the dispatcher and poller were joined");
        drop(first);
        assert!(BuilderService::start(recorded.options.clone()).is_ok(), "the next one starts once the first is gone");
    }
}
