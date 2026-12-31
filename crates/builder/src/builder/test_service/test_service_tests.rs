// codechi:test zut
use super::super::builder_test_support::service;

mod integration {
    use super::*;

    #[test]
    fn the_service_owns_its_state_until_teardown_finishes() {
        let (guard, recorded) = service("service-owner");
        let path = recorded.options.state_dir.clone();
        drop(recorded);
        assert!(path.is_dir());
        drop(guard);
        assert!(!path.exists());
    }
}
