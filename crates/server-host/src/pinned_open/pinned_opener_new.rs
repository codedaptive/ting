//! `PinnedOpener::new` (fork 4fdda779 pinned-open.ts:91).

use super::{PinnedOpener, PinnedOpenerDeps};
use std::sync::Arc;

impl PinnedOpener {
    pub fn new(deps: Arc<dyn PinnedOpenerDeps>) -> Self {
        Self {
            deps,
            stopped: Default::default(),
            flight: Default::default(),
            done: Default::default(),
            last_logged: Default::default(),
            failed: Default::default(),
        }
    }
}
