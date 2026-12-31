use super::OpenProjects;
use std::path::PathBuf;
use std::time::Instant;

impl OpenProjects {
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
        for entry in table.status.iter_mut() {
            if let Some(pinned) = answers.as_ref().and_then(|a| a.get(&entry.id.0)) {
                entry.pinned = *pinned;
            }
            entry.pinned |= kept.iter().any(|row| row.pinned && row.root == entry.id.0);
        }
        let expired: Vec<_> = table.status.extract_if(.., |entry| {
            entry.is_idle_and_unused(now, idle)
                && !entry.pinned
                && answers.as_ref().is_none_or(|a| a.contains_key(&entry.id.0))
        }).collect();
        table.rows = kept;
        drop(table);
        drop(expired);
        let pairs: Vec<(PathBuf, Option<String>)> =
            closing.into_iter().map(|row| (row.root, row.folder)).collect();
        self.tell_released(&pairs);
        pairs.into_iter().map(|(root, _)| root).collect()
    }
}
