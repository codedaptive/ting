use std::sync::PoisonError;

use super::indexed_project::IndexedProject;

impl IndexedProject {
    pub fn pooled_search_readers(&self) -> usize {
        self.search.lock().unwrap_or_else(PoisonError::into_inner).len()
    }
}
