use super::ReachFailure;
use std::fmt;

impl fmt::Display for ReachFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let prefix = "cannot reach or start the Ting server: ";
        match self {
            ReachFailure::NoSocketPath { state_dir } => write!(
                f,
                "{prefix}the state directory {} cannot be read, so it names no socket to connect to.",
                state_dir.display()
            ),
            ReachFailure::StateDirNotCreated { state_dir, error } => write!(
                f,
                "{prefix}the state directory {} cannot be created ({error}).",
                state_dir.display()
            ),
            ReachFailure::OtherVersion { theirs, ours, .. }
            | ReachFailure::OlderAfterStart { theirs, ours, .. }
            | ReachFailure::StartRefused { older: Some(theirs), ours, .. } => write!(
                f,
                "a ccting {theirs} server is running for this state dir; this is {ours}; stop it with ccting daemon --stop"
            ),
            ReachFailure::StartRefused { state_dir, older: None, .. } => write!(
                f,
                "{prefix}no server answered in {}, and starting one was not allowed.",
                state_dir.display()
            ),
            ReachFailure::PortHeld { port } => write!(
                f,
                "{prefix}a Ting server holds port {port} but this process cannot reach its socket; nothing started."
            ),
            ReachFailure::PortHeldByOther { port } => write!(
                f,
                "{prefix}port {port} is held by a process that does not answer as a Ting server; nothing started."
            ),
            ReachFailure::CannotCheck { reason } => write!(f, "{prefix}{reason}; nothing started."),
            ReachFailure::StartFailed { error } => write!(f, "{prefix}starting it failed ({error})."),
            ReachFailure::NoAnswer { log_file, waited } => write!(
                f,
                "{prefix}it was started but did not answer within {} seconds; its log is {}.",
                waited.as_secs(),
                log_file.display()
            ),
        }
    }
}
