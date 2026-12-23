use super::{ContextReads, StoreContext};
use crate::context::{FileReads, ResolutionContext};

impl<S: ContextReads> FileReads for StoreContext<'_, S> {
    fn read_file(&self, path: &str) -> Option<String> {
        ResolutionContext::read_file(self, path)
    }
}
