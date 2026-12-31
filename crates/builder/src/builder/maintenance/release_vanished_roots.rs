use std::path::{Path, PathBuf};

use super::super::hold_key::HoldKey;

pub(super) fn release_vanished_roots(held: &[(HoldKey, PathBuf)], release: &dyn Fn(&HoldKey)) -> Vec<HoldKey> {
    held.iter()
        .filter(|(key, file)| !Path::new(&key.root).exists() || !file.exists())
        .map(|(key, _)| key.clone())
        .inspect(|key| release(key))
        .collect()
}
