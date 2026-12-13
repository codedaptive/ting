//! Empty settings have a deterministic index folder.

use std::collections::HashMap;

use crate::scan_config::ScanConfig;

impl<Language> Default for ScanConfig<Language> {
    fn default() -> Self {
        ScanConfig {
            include: Vec::new(),
            exclude: Vec::new(),
            include_ignored: Vec::new(),
            overrides: HashMap::new(),
            index_folder: crate::DEFAULT_INDEX_FOLDER.into(),
        }
    }
}
