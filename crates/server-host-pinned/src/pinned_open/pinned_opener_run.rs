//! `PinnedOpener::run`, the body of one pass (fork 4fdda779 pinned-open.ts:115-146).

use super::reason_of::reason_of;
use super::unopenable_reason::unopenable_reason;
use super::PinnedOpener;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::PoisonError;

impl PinnedOpener {
    /// Lists the pinned roots (none when the list fails), forgets the log entries of roots no longer pinned, then
    /// opens each root that is not open and held and not skipped, until `stop`. `pass` makes sure only one runs.
    pub(super) fn run(&self) {
        let roots = self.deps.list_pinned().unwrap_or_default();
        let pinned: HashSet<&PathBuf> = roots.iter().collect();
        let mut last_logged = self.last_logged.lock().unwrap_or_else(PoisonError::into_inner);
        last_logged.retain(|root, _| pinned.contains(root));
        // One root at a time: after a restart every pinned root is opened, and each open queues a hold and a
        // catch-up on the builder, which must not be flooded at once.
        for root in &roots {
            if self.stopped.load(Ordering::SeqCst) {
                return;
            }
            if self.deps.is_open(root) {
                last_logged.remove(root);
                continue;
            }
            if let Some(skip) = unopenable_reason(root) {
                self.note(&mut last_logged, root, format!("skipped: {skip}"));
                continue;
            }
            match self.deps.open(root) {
                Ok(()) => {
                    last_logged.remove(root);
                }
                Err(err) => self.note(&mut last_logged, root, format!("not opened: {}", reason_of(&err))),
            }
        }
    }
}
