use std::collections::BTreeSet;

use ::resolve_base::module_config::module_config_languages;
use ::shared::Language;

pub(super) fn config_languages(files: &BTreeSet<String>) -> BTreeSet<Language> {
    module_config_languages(&files.iter().cloned().collect::<Vec<_>>()).into_iter().collect()
}
