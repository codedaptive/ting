use std::path::Path;

use ::shared::FileSource;

use super::load_parsed_config_with::load_parsed_config_with;
use super::scan_config_from::scan_config_from;
use crate::ScanConfig;

pub fn load_scan_config_with(files: &dyn FileSource, root: &Path) -> ScanConfig {
    scan_config_from(load_parsed_config_with(files, root), crate::env_index_folder())
}
