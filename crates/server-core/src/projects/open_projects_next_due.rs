use super::{OpenProjects, ProjectTable};
use std::time::Instant;

impl OpenProjects {
    pub(super) fn next_due(&self, table: &ProjectTable) -> Option<Instant> {
        let idle = self.idle?;
        table
            .rows
            .iter()
            .find(|row| !row.pinned)
            .map(|row| row.used_at)
            .into_iter()
            .chain(table.status.iter().filter(|entry| !entry.pinned).map(|entry| entry.used_at))
            .min()
            .map(|used| used + idle)
    }
}
