use std::path::Path;

use ::shared::FileSource;

use super::load_parsed_config_with::load_parsed_config_with;
use crate::ScanConfig;

pub fn load_scan_config_with(files: &dyn FileSource, root: &Path) -> ScanConfig {
    let config = load_parsed_config_with(files, root);
    ScanConfig {
        include: config.include,
        exclude: config.exclude,
        include_ignored: config.include_ignored,
        overrides: config.extensions,
        index_folder: crate::env_index_folder(),
    }
}
