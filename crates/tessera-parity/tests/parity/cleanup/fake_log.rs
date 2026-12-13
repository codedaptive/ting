//! The fake adapter's log in a sandbox: one line per verb it was given, and the stop observations.
use std::fs;
use std::path::Path;

pub fn fake_log(root: &Path) -> String {
    fs::read_to_string(root.join("fake.log")).unwrap_or_default()
}
