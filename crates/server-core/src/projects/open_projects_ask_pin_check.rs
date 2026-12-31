use super::OpenProjects;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::{Duration, Instant};

impl OpenProjects {
    pub(super) fn ask_pin_check(
        &self,
        now: Instant,
        idle: Duration,
    ) -> Option<HashMap<PathBuf, bool>> {
        let check = self.pin_check.get()?;
        let candidates: HashSet<PathBuf> = {
            let table = self.table.lock().unwrap_or_else(|e| e.into_inner());
            table
                .rows
                .iter()
                .filter(|r| r.is_idle_and_unused(now, idle))
                .map(|r| r.root.clone())
                .chain(table.status.iter().filter(|s| s.is_idle_and_unused(now, idle)).map(|s| s.id.0.clone()))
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
}
