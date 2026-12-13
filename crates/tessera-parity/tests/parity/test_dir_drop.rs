//! Delete a fixture only after its creation-owned children and descendant groups have been observed exited.
use crate::cleanup::guard_teardown;
use crate::test_dir::TestDir;

impl Drop for TestDir {
    fn drop(&mut self) {
        guard_teardown(&self.path, true);
    }
}
