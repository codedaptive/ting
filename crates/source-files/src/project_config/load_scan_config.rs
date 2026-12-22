use std::path::Path;

use super::load_scan_config_with;
use crate::{DiskFileSource, ScanConfig};

pub fn load_scan_config(root: &Path) -> ScanConfig {
    load_scan_config_with(&DiskFileSource, root)
}
