//! Do not detach a service that could keep writing after its test's scratch tree is removed. Mirrors the `Drop` of
//! `TestServiceThread` in crates/ccting/tests/sync/test_service_thread_drop.rs.

use crate::test_service_thread::TestServiceThread;

impl Drop for TestServiceThread {
    fn drop(&mut self) {
        if let Err(error) = self.finish() {
            // Preserve an existing test panic instead of aborting on a second one, but fail normal teardown.
            if !std::thread::panicking() {
                std::panic::resume_unwind(error);
            }
        }
    }
}
