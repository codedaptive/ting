//! `DetectionContext::probed`: the paths detection's filesystem probes touched.

use crate::detection_context::DetectionContext;

impl DetectionContext<'_> {
    /// Every path a filesystem probe of this context was given, root-relative as given, each once, sorted: the files
    /// whose state decided detection's answer.
    pub(crate) fn probed(&self) -> Vec<String> {
        self.probed.borrow().iter().cloned().collect()
    }
}
