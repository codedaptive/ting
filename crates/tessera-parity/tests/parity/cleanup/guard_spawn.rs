//! Register ownership at creation, before a second spawn or any fallible setup can run.
use std::io;
use std::path::Path;
use std::process::Command;

use super::guard_spawn_registered::guard_spawn_registered;

pub fn guard_spawn(root: &Path, command: &mut Command) -> io::Result<u32> {
    guard_spawn_registered(root, command, false).map(|(pid, _)| pid)
}
