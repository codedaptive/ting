use std::path::Path;

use ::shared::{EntryKind, FileSource};

use super::parse_config::parse_config;
use super::parsed_config::ParsedConfig;
use super::PROJECT_CONFIG_FILENAME;

pub(super) fn load_parsed_config_with(files: &dyn FileSource, root: &Path) -> ParsedConfig {
    let file = root.join(PROJECT_CONFIG_FILENAME);
    match files.metadata(&file) {
        Ok(stat) if stat.kind != EntryKind::Other => parse_config(files, &file),
        _ => ParsedConfig::default(),
    }
}
