//! A validated project snapshot keeps the discovery settings and ranking patterns together.

use crate::ScanConfig;

/// The settings that can be loaded from a single project file.
#[derive(Clone, Debug, PartialEq)]
pub struct ParsedConfig<L> {
    pub scan: ScanConfig<L>,
    pub deprioritize: Vec<String>,
}

impl<L> Default for ParsedConfig<L> {
    fn default() -> Self {
        Self {
            scan: ScanConfig::default(),
            deprioritize: Vec::new(),
        }
    }
}
