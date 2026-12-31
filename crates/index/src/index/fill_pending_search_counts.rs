use ::store::{Store, StoreError};

pub fn fill_pending_search_counts(store: &Store) -> Result<bool, StoreError> {
    match store.term_document_counts(&[], &[]) {
        Ok(_) => Ok(false),
        Err(StoreError::Unreadable { .. }) => {
            store.fill_search_counts()?;
            Ok(true)
        }
        Err(err) => Err(err),
    }
}
