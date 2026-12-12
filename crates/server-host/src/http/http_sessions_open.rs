use super::http_session_entry::HttpSessionEntry;
use super::http_session_idle::HTTP_SESSION_IDLE;
use super::max_http_sessions::MAX_HTTP_SESSIONS;
use super::{new_session_id, HttpSessions};
use crate::daemon::lock_ignoring_poison;
use crate::protocol::Session;
use std::io;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Instant;

impl HttpSessions {
    pub fn open(&self, session: Session, now: Instant) -> io::Result<String> {
        let id = new_session_id()?;
        let mut live = lock_ignoring_poison(&self.live);
        live.retain(|_, entry| now.saturating_duration_since(entry.last_use) < HTTP_SESSION_IDLE);
        if live.len() >= MAX_HTTP_SESSIONS {
            let oldest = live.iter().min_by_key(|(_, entry)| entry.last_use).map(|(key, _)| key.clone());
            if let Some(oldest) = oldest {
                live.remove(&oldest);
            }
        }
        live.insert(id.clone(), HttpSessionEntry { session: Arc::new(session), last_use: now });
        self.activity.fetch_add(1, Ordering::SeqCst);
        Ok(id)
    }
}
