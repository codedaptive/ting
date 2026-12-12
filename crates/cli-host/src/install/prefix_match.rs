use std::path::{Path, PathBuf};

pub fn prefix_match<'a>(exe: &Path, prefixes: &[(&'a str, PathBuf)]) -> Option<&'a str> {
    prefixes.iter().find_map(|(label, path)| exe.starts_with(path).then_some(*label))
}
