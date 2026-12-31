use std::collections::BTreeSet;
use std::sync::{Condvar, Mutex};

use super::pre_install_replay::PreInstallReplay;
use ::watcher::ChangeSet;

#[derive(Default)]
struct Held {
    installed: bool,
    full: bool,
    paths: BTreeSet<String>,
    replay: Option<PreInstallReplay>,
}

#[derive(Default)]
pub(super) struct PreInstallBuffer {
    held: Mutex<Held>,
    settled: Condvar,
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

    pub(super) fn settle(&self, replay: PreInstallReplay) {
        let mut held = self.held.lock().unwrap_or_else(|e| e.into_inner());
        held.installed = true;
        if held.replay.is_none() {
            held.replay = Some(replay);
        }
        self.settled.notify_all();
    }

    pub(super) fn wait_settled(&self) -> PreInstallReplay {
        let mut held = self.held.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if let Some(replay) = &held.replay {
                return replay.clone();
            }
            held = self.settled.wait(held).unwrap_or_else(|e| e.into_inner());
        }
    }
}
