use std::collections::HashSet;
use std::path::{Path, PathBuf};

use super::scope_ignores::ScopeIgnores;
use crate::discover::{DefaultIgnore, ScanConfig, ScanSkipStats};
use ::shared::{FileSource, GitignoreRules};

pub(super) struct IncludeWalk<'a> {
    pub(super) files: &'a dyn FileSource,
    pub(super) root: &'a Path,
    pub(super) config: &'a ScanConfig,
    pub(super) scope: &'a dyn ScopeIgnores,
    pub(super) stats: Option<&'a mut ScanSkipStats>,
    pub(super) include: GitignoreRules,
    pub(super) exclude: Option<GitignoreRules>,
    pub(super) defaults: DefaultIgnore,
    pub(super) visited: HashSet<PathBuf>,
    pub(super) unnamed_held: &'a mut HashSet<(String, usize)>,
    pub(super) held: &'a mut HashSet<String>,
    pub(super) seen: HashSet<String>,
    pub(super) out: Vec<String>,
}
