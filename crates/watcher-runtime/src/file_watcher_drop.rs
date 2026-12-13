//! `FileWatcher`'s drop: a dropped handle stops its watch.

use super::FileWatcher;

impl Drop for FileWatcher {
    fn drop(&mut self) {
        self.stop();
    }
}
