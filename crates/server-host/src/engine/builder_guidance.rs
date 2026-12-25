//! Lifecycle notes remembered by an engine for paths whose builder could not supply an index.

use crate::builder::UnbuiltDirectory;
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Default)]
pub(crate) struct BuilderGuidance {
    pub(crate) unbuilt_directories: HashMap<PathBuf, UnbuiltDirectory>,
}
