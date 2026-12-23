use std::path::Path;

use ::shared::FileSource;

use super::load_parsed_config_with::load_parsed_config_with;
use super::ProjectWatch;

pub fn load_project_watch_with(files: &dyn FileSource, root: &Path) -> ProjectWatch {
    load_parsed_config_with(files, root).watch
}
