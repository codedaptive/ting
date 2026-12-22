use std::sync::atomic::Ordering::Relaxed;

use super::shared_reader::SharedReader;
use crate::OverlayBase;

impl SharedReader {
    pub(super) fn pick(&self) -> &dyn OverlayBase {
        self.handles[self.next.fetch_add(1, Relaxed) % self.handles.len()].as_ref()
    }
}
