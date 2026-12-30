use std::path::{Path, PathBuf};

use super::{search_generation_path, search_tier_suffix};

pub(crate) fn search_file_owner(candidate: &Path) -> Option<(PathBuf, i64)> {
    let stem = candidate.file_name()?.to_str()?.strip_suffix(".db")?;
    let (name, rest) = stem.rsplit_once(".search")?;
    let store = candidate.with_file_name(format!("{name}.db"));
    let generation = leading_generation(rest)?;
    search_tier_suffix(&search_generation_path(&store, generation), candidate)
        .map(|_| (store, generation))
}

fn leading_generation(rest: &str) -> Option<i64> {
    let tail = rest.strip_prefix('-').unwrap_or_default();
    let end = tail.find(|c: char| !c.is_ascii_digit()).unwrap_or(tail.len());
    match &tail[..end] {
        "" => Some(0),
        digits => digits.parse().ok(),
    }
}
