use super::http_session_entry::HttpSessionEntry;
use std::collections::HashMap;
use std::sync::atomic::AtomicU64;
use std::sync::{Arc, Mutex};

#[derive(Default)]
pub struct HttpSessions {
    pub(super) activity: Arc<AtomicU64>,
    pub(super) live: Mutex<HashMap<String, HttpSessionEntry>>,
}
