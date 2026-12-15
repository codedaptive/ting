//! `RecordingBuilder::asked`: a snapshot of the builder requests recorded by a test.

use super::test_builder::RecordingBuilder;

impl<E: Clone, P> RecordingBuilder<E, P> {
    /// Return the requests recorded so far, in order.
    pub fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }
}
