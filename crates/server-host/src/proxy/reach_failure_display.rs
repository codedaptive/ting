//! `ReachFailure` as text.

use super::ReachFailure;
use std::fmt;

impl fmt::Display for ReachFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("cannot reach or start the Ting server: ")?;
        match self {
            ReachFailure::NoSocketPath { state_dir } => write!(
                f,
                "the state directory {} cannot be read, so it names no socket to connect to.",
                state_dir.display()
            ),
            ReachFailure::StateDirNotCreated { state_dir, error } => write!(
                f,
                "the state directory {} cannot be created ({error}).",
                state_dir.display()
            ),
            ReachFailure::OtherVersion { socket, theirs, ours } => write!(
                f,
                "a server of version {theirs} answers on {}, and this is version {ours}.",
                socket.display()
            ),
            ReachFailure::OlderAfterStart { socket, theirs, ours } => write!(
                f,
                "an older server, of version {theirs}, answered on {} after this version ({ours}) started one.",
                socket.display()
            ),
            ReachFailure::StartRefused { state_dir, older_answered: true } => write!(
                f,
                "an older server answered in {} and could not be stopped.",
                state_dir.display()
            ),
            ReachFailure::StartRefused { state_dir, older_answered: false } => write!(
                f,
                "no server answered in {}, and starting one was not allowed.",
                state_dir.display()
            ),
            ReachFailure::PortHeld { port } => write!(
                f,
                "a Ting server holds port {port} but this process cannot reach its socket; nothing started."
            ),
            ReachFailure::CannotCheck { reason } => write!(f, "{reason}; nothing started."),
            ReachFailure::StartFailed { error } => write!(f, "starting it failed ({error})."),
            ReachFailure::NoAnswer { log_file, waited } => write!(
                f,
                "it was started but did not answer within {} seconds; its log is {}.",
                waited.as_secs(),
                log_file.display()
            ),
        }
    }
}
