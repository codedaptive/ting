use std::path::Path;

use super::hold_key::HoldKey;
use super::{BuilderService, WatchKind};

impl BuilderService {
    pub fn watch_kind_in(&self, root: &Path, folder: Option<&str>) -> Option<WatchKind> {
        let key = HoldKey::of(root, folder);
        let state = self.shared.lock();
        state.holds.get(&key).filter(|hold| !hold.closed).and_then(|hold| hold.watch_kind)
    }
}
