// codechi:test zit
use super::builder_test_support::idle_shared;
use super::hold_key::HoldKey;
use super::init_from_sibling::init_from_sibling;
use super::sibling_init::SiblingInit;

mod integration {
    use super::*;

    #[test]
    fn zit_no_source_keeps_the_claim_for_the_cold_build() {
        let (shared, recorded) = idle_shared("init-from-sibling-no-source");
        let root = &recorded.options.state_dir;
        let key = HoldKey::of(root, None);
        shared.lock().building.insert(key.clone());
        assert!(matches!(init_from_sibling(&shared, root, &key, 12), SiblingInit::NoSource));
        let state = shared.lock();
        assert!(state.building.contains(&key));
        assert!(state.progress_requests.is_empty());
        assert!(state.queue.state().waiting.is_empty());
    }
}
