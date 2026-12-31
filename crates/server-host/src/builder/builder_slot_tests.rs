// codechi:test zut
use super::builder_slot::BuilderSlot;

fn shared_across_threads<T: Send + Sync>() {}

#[test]
fn a_slot_is_shareable_behind_the_builders_lock_and_starts_nothing_by_itself() {
    shared_across_threads::<std::sync::Mutex<BuilderSlot>>();
    for slot in [BuilderSlot::Idle, BuilderSlot::Stopped] {
        assert!(!matches!(slot, BuilderSlot::Running(_)));
    }
}
