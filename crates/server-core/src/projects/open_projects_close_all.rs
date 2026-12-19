use super::OpenProjects;
use std::path::PathBuf;

impl OpenProjects {
    pub fn close_all(&self) {
        let (rows, status) = {
            let mut table = self.table.lock().unwrap_or_else(|e| e.into_inner());
            table.closed = true;
            self.changed.notify_all();
            (std::mem::take(&mut table.rows), std::mem::take(&mut table.status))
        };
        drop(status);
        let pairs: Vec<(PathBuf, Option<String>)> =
            rows.into_iter().map(|row| (row.root, row.folder)).collect();
        self.tell_released(&pairs);
    }
}
