use super::LineageWatch;

impl LineageWatch {
    pub fn is_watching(&self) -> bool {
        self._watcher.is_some()
    }
}
