use crate::MemorySource;
use source_api::SourceLanguage;
use source_api::{SourceDiscovery, SourceScope};
use source_data::IndexAnswer;
use shared_model::ScanConfig;
use source_model::{lexical_path, optional_rules};
use std::path::Path;

impl SourceScope for MemorySource {
    fn would_index(&self, root: &Path, path: &Path, config: &ScanConfig) -> IndexAnswer {
        let relative = if path.is_absolute() {
            let Ok(rest) = path.strip_prefix(root) else {
                return IndexAnswer::OutsideRoot;
            };
            rest
        } else {
            path
        };
        let Some(rel) = lexical_path(&relative.to_string_lossy()) else {
            return IndexAnswer::OutsideRoot;
        };
        if self.scan_directory(root, config).contains(&rel) {
            return IndexAnswer::Indexed;
        }
        if let Err(error) = self.entry(&root.join(&rel)) {
            return match error.kind() {
                std::io::ErrorKind::InvalidInput => IndexAnswer::NotAFile,
                _ => IndexAnswer::Missing,
            };
        }
        source_model::unlisted_reason(&rel, optional_rules(&config.exclude).as_ref(), || {
            self.is_source_file(root, &rel, Some(&config.overrides))
        })
    }
}
