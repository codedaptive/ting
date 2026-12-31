// codechi:test zut
use super::pinned_engine::PinnedEngine;

#[test]
fn zut_the_opener_deps_can_be_shared_with_pass_threads() {
    fn assert_shared<T: Send + Sync>() {}
    assert_shared::<PinnedEngine>();
}
