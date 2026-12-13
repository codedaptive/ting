//! A fixture's early teardown guard. Creation ownership lives in the root registry even before this guard exists.
use std::path::PathBuf;

pub struct Reaper {
    pub root: PathBuf,
}
