use super::{Fault, FaultLog, RecordingFaultLog};

impl FaultLog for RecordingFaultLog {
    fn record(&self, fault: &Fault) {
        self.0.lock().unwrap_or_else(|error| error.into_inner()).push(fault.clone());
    }
}
