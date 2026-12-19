use super::StoreContext;
use crate::context::{FileReads, ResolutionContext};

impl FileReads for StoreContext<'_> {
    fn read_file(&self, path: &str) -> Option<String> {
        ResolutionContext::read_file(self, path)
    }
}
