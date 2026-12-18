use super::ProjectBuilder;
use std::sync::{Arc, Mutex};

pub struct BuilderFreshSync {
    pub(super) builder: Arc<dyn ProjectBuilder>,
    pub(super) folder: Option<String>,
    pub(super) queued: Arc<Mutex<Option<u32>>>,
}
