use super::search_reader::SearchReader;

impl SearchReader {
    pub fn is_current(&mut self, store: &dyn ::store::IndexLayer) -> Result<bool, String> {
        self.matched_stamp = None;
        self.refresh()?;
        let content_revision = store
            .content_revision()
            .map_err(|err| format!("search sidecar: reading the store's content revision: {err}"))?;
        self.matched_stamp = self
            .store_revision()
            .filter(|stamp| *stamp == content_revision);
        Ok(self.matched_stamp.is_some())
    }
}
