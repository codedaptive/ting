//! `OpenProjects::close_idle`.

use super::{OpenProjects, ProjectTable};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use std::collections::HashMap;

impl OpenProjects {
    /// Closes every row unused for the idle timeout as of `now` whose root the pin check does not call pinned,
    /// each root and data folder on its own, tells the release hook each closed row's root and folder key, and
    /// returns their roots, oldest first. A project a call is still
    /// using is kept (its handle is shared beyond the table) and looked at again on the next pass. Nothing closes
    /// when the timeout is None. With a pin check set, the idle and unused roots are taken under the table's
    /// lock, the check is asked once for each with the lock dropped (it may read files, or the table), and the
    /// table is locked again to close those still idle, unused and not pinned; each row asked records its
    /// answer for `next_due`. As the fork's `trimProjects`, which skips a pinned root on the idle pass only
    /// (`src/mcp/tools.ts`, `if (!this.closing && pinned(root)) continue;`), through `projectRootPinned`.
    pub fn close_idle(&self, now: Instant) -> Vec<PathBuf> {
        let Some(idle) = self.idle else {
            return Vec::new();
        };
        let answers = self.ask_pin_check(now, idle);
        let mut table = self.table.lock().unwrap_or_else(|e| e.into_inner());
        for row in table.rows.iter_mut() {
            if let Some(pinned) = answers.as_ref().and_then(|a| a.get(&row.root)) {
                row.pinned = *pinned;
            }
        }
        let (closing, kept): (Vec<_>, Vec<_>) =
            std::mem::take(&mut table.rows).into_iter().partition(|r| {
                r.is_idle_and_unused(now, idle)
                    && !r.pinned
                    && answers.as_ref().is_none_or(|a| a.contains_key(&r.root))
            });
        table.rows = kept;
        drop(table);
        let pairs: Vec<(PathBuf, Option<String>)> =
            closing.into_iter().map(|row| (row.root, row.folder)).collect();
        self.tell_released(&pairs);
        pairs.into_iter().map(|(root, _)| root).collect()
    }

    /// The pin check's answer for each root idle and unused as of `now`, asked once per root with the table's
    /// lock dropped (the check may read files, or the table); None when no check is set.
    pub(super) fn ask_pin_check(
        &self,
        now: Instant,
        idle: Duration,
    ) -> Option<HashMap<PathBuf, bool>> {
        let check = self.pin_check.get()?;
        let candidates: Vec<PathBuf> = {
            let table = self.table.lock().unwrap_or_else(|e| e.into_inner());
            table
                .rows
                .iter()
                .filter(|r| r.is_idle_and_unused(now, idle))
                .map(|r| r.root.clone())
                .collect()
        };
        Some(
            candidates
                .into_iter()
                .map(|root| {
                    let pinned = check(&root);
                    (root, pinned)
                })
                .collect(),
        )
    }

    /// When the least recently used project in `table` that is not recorded pinned becomes idle; None when every
    /// row is recorded pinned, the table is empty, or nothing ever idles out. The rows are in last-use order, so
    /// the first unpinned one is due first. It reads only the flag `close_idle` recorded and never asks the pin
    /// check, so the idle closer does not spin on a pinned first row: the fork's `scheduleIdleRelease` likewise
    /// arms nothing for a pinned project (`src/mcp/tools.ts`, `if (projectRootPinned(root)) continue;`).
    pub(super) fn next_due(&self, table: &ProjectTable) -> Option<Instant> {
        let idle = self.idle?;
        table
            .rows
            .iter()
            .find(|row| !row.pinned)
            .map(|row| row.used_at + idle)
    }
}
