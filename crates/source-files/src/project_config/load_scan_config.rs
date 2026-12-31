use std::path::Path;

use super::load_parsed_config::load_parsed_config;
use super::scan_config_from::scan_config_from;
use crate::ScanConfig;

pub fn load_scan_config(root: &Path) -> ScanConfig {
    scan_config_from(load_parsed_config(root), crate::env_index_folder())
}
