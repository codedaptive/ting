//! Observe owned exits without deleting the fixture; TestDir uses the same boundary before removing its folder.
use super::{guard_teardown, Reaper};

impl Drop for Reaper {
    fn drop(&mut self) {
        guard_teardown(&self.root, false);
    }
}
