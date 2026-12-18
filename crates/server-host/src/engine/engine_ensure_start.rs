use super::Engine;
use std::path::Path;

impl Engine {
    pub(crate) fn ensure_start(&self, project_path: &Path, anchor_root: &Path, folder: Option<&str>) {
        let Some(builder) = self.builder.clone() else {
            return;
        };
        let started = self.ensures_started.clone();
        let key = (project_path.to_path_buf(), folder.map(str::to_owned));
        if !started.lock().unwrap_or_else(|e| e.into_inner()).insert(key.clone()) {
            return;
        }
        let anchor = anchor_root.to_path_buf();
        std::thread::spawn(move || {
            builder.ensure_in(&key.0, &anchor, key.1.as_deref());
            started.lock().unwrap_or_else(|e| e.into_inner()).remove(&key);
        });
    }
}
