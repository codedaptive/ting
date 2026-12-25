use std::collections::HashMap;

pub use crate::test_support::{cache_lock, config_path, mtime, set_mtime, strings, write_config};
pub use ::shared::test_support::TempDir;
use ::shared::Language;

pub fn language_map(pairs: &[(&str, Language)]) -> HashMap<String, Language> {
    pairs.iter().map(|(ext, language)| (ext.to_string(), *language)).collect()
}
