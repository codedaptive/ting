use super::project_id::ProjectId;
use super::{OpenProjects, ProjectHandle};
use std::sync::Arc;

impl OpenProjects {
    pub(super) fn retire_status(&self, id: &ProjectId, handle: &Arc<dyn ProjectHandle>) {
        let mut table = self.table.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(i) = table.status.iter().position(|entry| {
            entry.id == *id && Arc::ptr_eq(&entry.handle, handle)
        }) {
            let entry = table.status.swap_remove(i);
            table.status_retired.retain(|(_, _, reader)| reader.strong_count() > 0);
            table.status_retired.push((entry.id, entry.stack, Arc::downgrade(handle)));
            self.changed.notify_all();
        }
    }
}
