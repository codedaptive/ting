use super::ColdContext;
use crate::context::split_lines::split_lines;
use std::path::PathBuf;
use std::sync::Arc;

const MAX_CACHED_FILE_BYTES: usize = 256 * 1024;
impl ColdContext {
    pub(super) fn disk_path(&self, path: &str) -> PathBuf {
        if path.is_empty() {
            self.root.clone()
        } else {
            self.root.join(path)
        }
    }

    pub(super) fn read_file_arc(&self, path: &str) -> Option<Arc<str>> {
        if let Some(hit) = self.file_text.get(path) {
            return hit;
        }
        match std::fs::read_to_string(self.disk_path(path)).ok() {
            Some(text) => {
                let arc: Arc<str> = Arc::from(text);
                if arc.len() <= MAX_CACHED_FILE_BYTES {
                    self.file_text.insert(path, Some(Arc::clone(&arc)));
                }
                Some(arc)
            }
            None => {
                self.file_text.insert(path, None);
                None
            }
        }
    }
    pub(super) fn cached_lines(&self, path: &str) -> Option<Arc<[String]>> {
        if let Some(hit) = self.file_lines.get(path) {
            return hit;
        }
        match self.read_file_arc(path) {
            Some(text) => {
                let lines = split_lines(&text);
                if text.len() <= MAX_CACHED_FILE_BYTES {
                    self.file_lines.insert(path, Some(Arc::clone(&lines)));
                }
                Some(lines)
            }
            None => {
                self.file_lines.insert(path, None);
                None
            }
        }
    }
}
