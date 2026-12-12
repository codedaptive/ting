use super::{IndexedProject, SearchLease};
use ::search::search::corpus::SearchReader;
use std::sync::PoisonError;

impl IndexedProject {
    pub fn search(&self) -> Result<SearchLease<'_>, String> {
        let idle = self.search.lock().unwrap_or_else(PoisonError::into_inner).pop();
        let reader = match idle {
            Some(reader) => Some(reader),
            None => SearchReader::open(&self.search_path)?,
        };
        Ok(SearchLease { project: self, reader })
    }
}
