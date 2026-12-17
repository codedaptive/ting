use graph_data::GraphError;
use std::sync::Mutex;

/// A resolution read can return an empty result while retaining its first error for the write gate.
#[derive(Default)]
pub struct ReadErrors(Mutex<Option<GraphError>>);

impl ReadErrors {
    /// Return and clear the first error since the last call.
    pub fn take(&self) -> Option<GraphError> {
        self.0.lock().ok().and_then(|mut slot| slot.take())
    }

    /// Return the value or remember the failure and return the default.
    pub fn keep<T: Default>(&self, read: Result<T, GraphError>) -> T {
        read.unwrap_or_else(|err| {
            if let Ok(mut slot) = self.0.lock() {
                slot.get_or_insert(err);
            }
            T::default()
        })
    }
}
