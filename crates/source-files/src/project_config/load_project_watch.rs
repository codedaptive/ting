use std::path::Path;

use super::load_parsed_config::load_parsed_config;
use super::ProjectWatch;

pub fn load_project_watch(root: &Path) -> ProjectWatch {
    load_parsed_config(root).watch
}
