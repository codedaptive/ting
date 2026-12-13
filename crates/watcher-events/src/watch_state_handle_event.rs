//! `WatchState::handle_event`: one message from the OS watch.

use std::time::Instant;

use notify::event::{AccessKind, AccessMode};
use notify::EventKind;

use super::classify_watch_error::classify_watch_error;
use super::degrade_reasons::{exhaustion_reason, inotify_limit_reason};
use super::watch_error_kind::WatchErrorKind;
use super::watch_state::WatchState;

impl WatchState {
    /// An event: an OS overflow (`need_rescan`: inotify's queue overflowed, FSEvents dropped history) asks for a
    /// tree refresh and a full rescan; reads are dropped; each path of anything else goes to `handle_path`.
    /// An error: exhaustion degrades; otherwise the watches it names are closed (the fork's per-watch error
    /// handler), the inotify limit also warning once, and an error naming no watch is logged.
    pub fn handle_event(&mut self, message: notify::Result<notify::Event>, now: Instant) {
        if self.stopped {
            return;
        }
        let event = match message {
            Ok(event) => event,
            Err(error) => {
                let kind = classify_watch_error(&error);
                if kind == WatchErrorKind::Exhausted {
                    self.degrade(&exhaustion_reason());
                    return;
                }
                if kind == WatchErrorKind::InotifyLimit && !self.inotify_limit_warned {
                    self.inotify_limit_warned = true;
                    eprintln!("[Ting] {}", inotify_limit_reason());
                }
                let closed: Vec<_> = error.paths.iter().filter(|p| self.watched.contains_key(*p)).cloned().collect();
                if closed.is_empty() && kind == WatchErrorKind::Other {
                    eprintln!("[Ting] File watcher error: {error}");
                }
                for dir in closed {
                    self.unwatch_dir(&dir);
                }
                return;
            }
        };
        if event.need_rescan() {
            self.pending.request_rescan();
            self.schedule_tree_refresh(now);
            self.schedule_flush(now);
        }
        if let EventKind::Access(kind) = event.kind {
            // A close after writing is the one access that means the content changed.
            if kind != AccessKind::Close(AccessMode::Write) {
                return;
            }
        }
        let created = matches!(event.kind, EventKind::Create(_));
        for path in &event.paths {
            self.handle_path(path, created, now);
        }
    }
}
