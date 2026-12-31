use ::store::{IndexCompletion, StoreError};

pub(crate) fn waiting_count(
    completion: Result<IndexCompletion, StoreError>,
    count: impl FnOnce() -> Result<usize, StoreError>,
) -> usize {
    match completion {
        Ok(IndexCompletion::Incomplete | IndexCompletion::Unrecorded) => count().unwrap_or_default(),
        Ok(IndexCompletion::Complete) | Err(_) => 0,
    }
}
