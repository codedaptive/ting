use super::{BuilderFreshSync, ProjectBuilder};
use std::sync::Arc;

impl BuilderFreshSync {
    pub fn new_in(builder: Arc<dyn ProjectBuilder>, folder: Option<String>) -> BuilderFreshSync {
        BuilderFreshSync { builder, folder, queued: Default::default() }
    }
}
