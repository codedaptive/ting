//! `WatchSync`'s drop: a dropped handle stops.

use super::WatchSync;

impl Drop for WatchSync {
    fn drop(&mut self) {
        self.stop();
    }
}
