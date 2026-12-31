//! Keep the service fixture's explicit join API while owning teardown on unwind too. Mirrors
//! `TestServiceThread::join` in crates/ccting/tests/sync/test_service_thread_join.rs.

use crate::test_service_thread::TestServiceThread;

impl TestServiceThread {
    pub fn join(mut self) -> std::thread::Result<()> {
        self.finish()
    }
}
