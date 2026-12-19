use std::collections::BTreeSet;
use std::sync::Mutex;

use ::watcher::ChangeSet;

#[derive(Default)]
struct Held {
    installed: bool,
    full: bool,
    paths: BTreeSet<String>,
}

#[derive(Default)]
pub(super) struct PreInstallBuffer {
    held: Mutex<Held>,
}

impl PreInstallBuffer {
    pub(super) fn offer(&self, changes: &ChangeSet) -> bool {
        let mut held = self.held.lock().unwrap_or_else(|e| e.into_inner());
        if held.installed {
            return false;
        }
        held.full |= changes.full_rescan;
        held.paths.extend(changes.added.iter().chain(&changes.changed).chain(&changes.removed).cloned());
        true
    }

    pub(super) fn drain(&self) -> Option<Vec<String>> {
        let mut held = self.held.lock().unwrap_or_else(|e| e.into_inner());
        if held.installed {
            return None;
        }
        held.installed = true;
        let paths = std::mem::take(&mut held.paths);
        if held.full {
            Some(Vec::new())
        } else if paths.is_empty() {
            None
        } else {
            Some(paths.into_iter().collect())
        }
    }
}
