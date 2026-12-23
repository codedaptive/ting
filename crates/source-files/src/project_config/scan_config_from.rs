use super::parsed_config::ParsedConfig;
use crate::ScanConfig;

pub(super) fn scan_config_from(config: ParsedConfig, index_folder: String) -> ScanConfig {
    ScanConfig {
        include: config.include,
        exclude: config.exclude,
        include_ignored: config.include_ignored,
        overrides: config.extensions,
        index_folder,
    }
}
