//! `StoreGraph::settle`: a store read's result as a `GraphReader` value.

use ::store_kit::StoreError;

use super::store_graph::StoreGraph;

impl StoreGraph {
    /// The read's value, or `neutral` when it failed; the error is kept for `take_error` unless one is kept already.
    /// A poisoned lock (a panic elsewhere while it was held) is still used: the slot holds only an error.
    pub(super) fn settle<T>(&self, result: Result<T, StoreError>, neutral: T) -> T {
        match result {
            Ok(value) => value,
            Err(err) => {
                let mut slot = match self.error.lock() {
                    Ok(slot) => slot,
                    Err(poisoned) => poisoned.into_inner(),
                };
                if slot.is_none() {
                    *slot = Some(err);
                }
                neutral
            }
        }
    }
}
