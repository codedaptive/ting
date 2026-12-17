// codechi:test zit
use std::path::Path;

use super::super::builder_test_support::service;
use super::super::BuilderService;

mod integration {
    use super::*;

    #[test]
    fn the_guard_borrows_as_a_service() {
        let (guard, _recorded) = service("service-borrow");
        let borrowed: &BuilderService = &guard;
        assert!(borrowed.freshness(Path::new("/unheld")).is_none());
    }
}
