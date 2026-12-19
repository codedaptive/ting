use super::reason_of::reason_of;
use super::unopenable_reason::unopenable_reason;
use super::{PinnedOpenFailure, PinnedOpener};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::PoisonError;

impl PinnedOpener {
    pub(super) fn run(&self) {
        let roots = self.deps.list_pinned().unwrap_or_default();
        let pinned: HashSet<&PathBuf> = roots.iter().collect();
        let mut last_logged = self.last_logged.lock().unwrap_or_else(PoisonError::into_inner);
        let mut failed = self.failed.lock().unwrap_or_else(PoisonError::into_inner);
        last_logged.retain(|root, _| pinned.contains(root));
        for root in &roots {
            if self.stopped.load(Ordering::SeqCst) {
                return;
            }
            if self.deps.is_open(root) {
                last_logged.remove(root);
                failed.remove(root);
                continue;
            }
            let before = failed.get(root).copied();
            if before == Some(None) {
                continue;
            }
            if let Some(skip) = unopenable_reason(root) {
                self.note(&mut last_logged, root, format!("skipped: {skip}"));
                continue;
            }
            let finished = self.deps.is_held(root);
            if before.is_some_and(|was| was != Some(false) || !finished) {
                failed.insert(root.clone(), Some(finished));
                continue;
            }
            match self.deps.open(root) {
                Ok(()) => {
                    last_logged.remove(root);
                    failed.remove(root);
                }
                Err(failure) => {
                    let (reason, spent) = match &failure {
                        PinnedOpenFailure::Building(note) => (note, false),
                        PinnedOpenFailure::Failed(message) => (message, true),
                    };
                    let record = if spent { None } else { before.map_or(Some(finished), |_| None) };
                    failed.insert(root.clone(), record);
                    self.note(&mut last_logged, root, format!("not opened: {}", reason_of(reason)));
                }
            }
        }
    }
}
