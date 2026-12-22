use std::path::Path;

use super::load_parsed_config_with::load_parsed_config_with;
use super::parsed_config::ParsedConfig;
use crate::DiskFileSource;

pub(super) fn load_parsed_config(root: &Path) -> ParsedConfig {
    load_parsed_config_with(&DiskFileSource, root)
}
