use super::{IndexedProject, SearchLease};
use ::search::search::corpus::SearchReader;
use std::sync::PoisonError;

impl IndexedProject {
    pub fn search(&self) -> Result<SearchLease<'_>, String> {
        let store: &dyn ::store::IndexLayer = match self.base.as_deref() {
            Some(base) => base,
            None => self.graph.store(),
        };
        let reader = loop {
            let idle = self.search.lock().unwrap_or_else(PoisonError::into_inner).pop();
            let Some(mut held) = idle else {
                break SearchReader::open_current(&self.search_path, store)?;
            };
            if matches!(held.is_current(store), Ok(true)) {
                break Some(held);
            }
        };
        Ok(SearchLease { project: self, reader })
    }
}
