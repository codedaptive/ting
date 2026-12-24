use std::path::{Path, PathBuf};

use super::{own_generation_file_path, DATABASE_FILENAME};

pub(super) fn store_file_for(name: &str) -> PathBuf {
    own_generation_file(name).unwrap_or_else(|| DATABASE_FILENAME.into())
}

fn own_generation_file(name: &str) -> Option<PathBuf> {
    let (number, _) = name.strip_prefix("ccting-own-")?.split_once('.')?;
    Some(own_generation_file_path(Path::new(""), number.parse().ok()?))
}
