//! Current disk bytes and their identity, local to one explore call.
pub struct FileSnapshot {
    pub text: String,
    pub fingerprint: String,
    pub stale: bool,
}
