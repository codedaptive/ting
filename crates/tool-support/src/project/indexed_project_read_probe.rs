use super::IndexedProject;
#[cfg(any(test, feature = "test-support"))]
use std::sync::Arc;

impl IndexedProject {
    #[cfg(any(test, feature = "test-support"))]
    pub fn set_read_probe(&self, probe: Arc<dyn Fn() + Send + Sync>) {
        let _ = self.read_probe.set(probe);
    }

    pub(super) fn probe_read(&self) {
        #[cfg(any(test, feature = "test-support"))]
        if let Some(probe) = self.read_probe.get() {
            probe();
        }
    }
}
