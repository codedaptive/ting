//! `WatchState::watch_dir`: add one folder's watch, within the caps.

use std::path::Path;

use notify::RecursiveMode;

use super::classify_watch_error::classify_watch_error;
use super::degrade_reasons::{exhaustion_reason, inotify_limit_reason};
use ::shared::PROGRAM_NAME;
use super::watch_error_kind::WatchErrorKind;
use super::watch_state::WatchState;

/// Recursive streams (one per linked folder on macOS and Windows) cost far more than an inotify entry, so they get
/// their own hard ceiling, still honouring a lower configured cap.
const MAX_RECURSIVE_STREAMS: usize = 256;

impl WatchState {
    /// The fork's `watchDirectory`: watches `dir` (whose real folder is `real`) unless it already is, the cap is
    /// reached (warned once), or the inotify budget is spent. Exhaustion degrades; the inotify limit warns once and
    /// stops further watches; any other failure skips this folder quietly.
    pub(super) fn watch_dir(&mut self, dir: &Path, real: &Path) {
        if self.stopped || self.inotify_limit_warned || self.watched.contains_key(dir) {
            return;
        }
        let cap = if self.recursive { self.max_watches.min(MAX_RECURSIVE_STREAMS) } else { self.max_watches };
        if self.watched.len() >= cap {
            if !self.cap_warned {
                self.cap_warned = true;
                eprintln!("[Ting] File watcher hit its folder-watch cap ({cap}); the rest of the tree relies on `{PROGRAM_NAME} sync`.");
            }
            return;
        }
        let Some(watcher) = self.watcher.as_mut() else { return };
        let mode = if self.recursive { RecursiveMode::Recursive } else { RecursiveMode::NonRecursive };
        match watcher.watch(dir, mode) {
            Ok(()) => {
                self.watched.insert(dir.to_path_buf(), real.to_path_buf());
            }
            Err(error) => match classify_watch_error(&error) {
                WatchErrorKind::Exhausted => self.degrade(&exhaustion_reason()),
                WatchErrorKind::InotifyLimit => {
                    self.inotify_limit_warned = true;
                    eprintln!("[Ting] {}", inotify_limit_reason());
                }
                WatchErrorKind::Other => {}
            },
        }
    }
}

impl WatchState {
    /// The fork's `unwatchDir`, for a folder that errored, vanished or left the scope; its pending gone check goes too.
    pub(super) fn unwatch_dir(&mut self, dir: &Path) {
        self.gone_checks.remove(dir);
        if self.watched.remove(dir).is_some() {
            if let Some(watcher) = self.watcher.as_mut() {
                let _ = watcher.unwatch(dir);
            }
        }
    }
}
