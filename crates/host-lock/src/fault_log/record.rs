use super::{Fault, FaultLog, FaultLogTarget, FileFaultLog, fault_log_line};
use crate::log_file::{append_bounded, append_line};
use std::time::{SystemTime, UNIX_EPOCH};

impl FaultLog for FileFaultLog {
    fn record(&self, fault: &Fault) {
        let Ok(now) = SystemTime::now().duration_since(UNIX_EPOCH) else {
            return;
        };
        let line = fault_log_line(now.as_secs(), &self.version, fault);
        let _ = match &self.target {
            FaultLogTarget::Own(dir) => append_bounded(dir, ["faults.jsonl.1", "faults.jsonl"], &line, 16 * 1024 * 1024),
            FaultLogTarget::Named(path) => append_line(path, &line),
        };
    }
}
