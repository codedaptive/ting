use super::{Fault, RecordingFaultLog};

impl RecordingFaultLog {
    pub fn faults(&self) -> Vec<Fault> {
        self.0.lock().unwrap_or_else(|error| error.into_inner()).clone()
    }
}
