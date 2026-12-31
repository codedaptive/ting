use std::io;
use std::path::Path;

use super::add_include_ignored_patterns_with;
use crate::DiskFileSource;

pub fn add_include_ignored_patterns(root: &Path, patterns: &[String]) -> io::Result<usize> {
    add_include_ignored_patterns_with(&DiskFileSource, root, patterns)
}
