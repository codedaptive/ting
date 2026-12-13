//! `RecordingBuilder::asked`: a snapshot of the builder requests recorded by a test.

use super::test_builder::RecordingBuilder;

impl RecordingBuilder {
    pub fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }
}
