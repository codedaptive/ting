use super::OpenProjects;
use std::path::PathBuf;

impl OpenProjects {
    pub fn held_folders(&self) -> Vec<(PathBuf, Option<String>)> {
        let table = self.table.lock().unwrap_or_else(|e| e.into_inner());
        table.rows.iter().map(|r| (r.root.clone(), r.folder.clone())).collect()
    }
}
