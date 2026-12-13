//! The owning teardown Reaper and TestDir use: the shared boundary without an observation script. It uses the real
//! clock and kernel group probes unless the fixture has a controlled probe errno.
use std::path::Path;

use super::{guard_teardown_with, GuardReport};

pub fn guard_teardown(root: &Path, remove: bool) -> GuardReport {
    guard_teardown_with(root, remove, None)
}
