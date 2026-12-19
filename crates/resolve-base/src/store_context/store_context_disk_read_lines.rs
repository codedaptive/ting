use std::sync::Arc;

use super::StoreContext;
use crate::context::split_lines::split_lines;
use crate::context::ResolutionContext;

impl StoreContext<'_> {
    pub(super) fn disk_read_lines(&self, path: &str) -> Option<Arc<[String]>> {
        self.memoized("read_lines", path, |m| &mut m.file_lines, || {
            Ok(self.read_file(path).as_deref().map(split_lines))
        })
    }
}
