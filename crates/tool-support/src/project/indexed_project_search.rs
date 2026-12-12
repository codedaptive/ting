use super::{IndexedProject, SearchLease};
use ::search::search::corpus::SearchReader;
use std::sync::PoisonError;

impl IndexedProject {
    pub fn search(&self) -> Result<SearchLease<'_>, String> {
        let store = self.base.as_ref().unwrap_or_else(|| self.graph.store());
        let reader = loop {
            let idle = self.search.lock().unwrap_or_else(PoisonError::into_inner).pop();
            match idle {
                Some(mut held) if matches!(held.is_current(store), Ok(false)) => drop(held),
                Some(held) => break Some(held),
                None => break SearchReader::open_current(&self.search_path, store)?,
            }
        };
        Ok(SearchLease { project: self, reader })
    }
}
