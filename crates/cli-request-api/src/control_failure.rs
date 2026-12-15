//! Why a CLI control request has no answer to print.

/// The failure of one request a CLI command sends the machine server on its control connection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ControlFailure {
    /// The server found no initialized index at the request's index root, or the command's start uncovered by
    /// it (the error named `NOT_INITIALIZED`; not while a first build is in progress); the command prints its own not-initialized text.
    NotInitialized,
    /// The sentence the command prints before it exits 1: why the server could not be reached, started or
    /// asked, or the server's error message.
    Failed(String),
}
