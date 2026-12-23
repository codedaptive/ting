use super::search_reader::SearchReader;

impl SearchReader {
    pub fn is_current(&mut self, store: &dyn ::store::IndexLayer) -> Result<bool, String> {
        self.refresh()?;
        let content_revision = store
            .content_revision()
            .map_err(|err| format!("search sidecar: reading the store's content revision: {err}"))?;
        Ok(self.store_revision() == Some(content_revision))
    }
}
