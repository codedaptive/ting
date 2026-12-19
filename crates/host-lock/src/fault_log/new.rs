use super::{FaultLogTarget, FileFaultLog};

impl FileFaultLog {
    pub fn new(target: FaultLogTarget, version: &str) -> Self {
        Self { target, version: version.to_owned() }
    }
}
