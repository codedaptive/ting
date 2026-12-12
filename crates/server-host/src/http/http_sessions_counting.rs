use super::HttpSessions;
use std::sync::atomic::AtomicU64;
use std::sync::Arc;

impl HttpSessions {
    pub fn counting(activity: Arc<AtomicU64>) -> HttpSessions {
        HttpSessions { activity, live: Default::default() }
    }
}
