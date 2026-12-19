use std::path::PathBuf;
use std::time::Duration;

#[derive(Debug)]
pub enum ReachFailure {
    NoSocketPath { state_dir: PathBuf },
    StateDirNotCreated { state_dir: PathBuf, error: std::io::Error },
    OtherVersion { socket: PathBuf, theirs: String, ours: String },
    OlderAfterStart { socket: PathBuf, theirs: String, ours: String },
    StartRefused { state_dir: PathBuf, older: Option<String>, ours: String },
    PortHeld { port: u16 },
    PortHeldByOther { port: u16 },
    CannotCheck { reason: String },
    StartFailed { error: std::io::Error },
    NoAnswer { log_file: PathBuf, waited: Duration },
}
