use super::FaultLogTarget;

pub struct FileFaultLog {
    pub(super) target: FaultLogTarget,
    pub(super) version: String,
}
