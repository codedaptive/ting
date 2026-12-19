use super::ProjectBuilder;
use ::server_core::protocol::QueuePlace;
use std::sync::{Arc, Mutex};

pub struct BuilderFreshSync {
    pub(super) builder: Arc<dyn ProjectBuilder>,
    pub(super) folder: Option<String>,
    pub(super) queued: Arc<Mutex<Option<QueuePlace>>>,
}
