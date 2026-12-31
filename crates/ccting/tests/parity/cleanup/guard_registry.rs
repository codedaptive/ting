//! The registry leaves TestDir's path-only construction compatible with the exclusive allocator.
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

use super::GuardFixture;

pub fn guard_registry() -> &'static Mutex<BTreeMap<PathBuf, GuardFixture>> {
    static FIXTURES: OnceLock<Mutex<BTreeMap<PathBuf, GuardFixture>>> = OnceLock::new();
    FIXTURES.get_or_init(|| Mutex::new(BTreeMap::new()))
}
