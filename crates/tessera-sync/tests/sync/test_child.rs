//! A test child process that is reaped before its scratch tree can be dropped.

use std::process::Child;

/// Declare after the owning temp tree; unwinding kills and reaps the child before removing its files.
pub struct TestChild(pub Child);
