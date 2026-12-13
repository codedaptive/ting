//! Reap test-owned children on success and unwinding.

use crate::test_child::TestChild;

impl Drop for TestChild {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
