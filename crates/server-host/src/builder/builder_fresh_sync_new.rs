use super::{BuilderFreshSync, ProjectBuilder};
use std::sync::Arc;

impl BuilderFreshSync {
    pub fn new(builder: Arc<dyn ProjectBuilder>) -> BuilderFreshSync {
        BuilderFreshSync { builder, folder: None, queued: Default::default() }
    }
}
