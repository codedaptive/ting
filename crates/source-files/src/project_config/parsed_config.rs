use std::collections::HashMap;

use ::shared::Language;

use super::ProjectWatch;

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct ParsedConfig {
    pub extensions: HashMap<String, Language>,
    pub include_ignored: Vec<String>,
    pub exclude: Vec<String>,
    pub include: Vec<String>,
    pub deprioritize: Vec<String>,
    pub watch: ProjectWatch,
}
