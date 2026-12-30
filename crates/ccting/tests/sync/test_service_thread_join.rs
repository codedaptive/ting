//! Keep the service fixture's explicit join API while owning teardown on unwind too.

use crate::test_service_thread::TestServiceThread;

impl TestServiceThread {
    pub fn join(mut self) -> std::thread::Result<()> {
        self.finish()
    }
}
