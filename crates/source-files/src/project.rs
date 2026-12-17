use crate::DiskSource;
use source_api::{IgnoreMatcher, SourceIgnore, SourceRepositories, SourceSettingsWrite};
use shared_model::ScanConfig;
use std::{io, path::Path};

impl SourceIgnore for DiskSource {
    fn build_default_ignore(&self, root: &Path) -> IgnoreMatcher {
        let rules = source_files_ignore::build_default_ignore(root);
        Box::new(move |rel| rules.ignores(rel))
    }

    fn build_scope_ignore(&self, root: &Path, config: &ScanConfig, embedded: Option<&[String]>) -> IgnoreMatcher {
        let rules = crate::build_scope_ignore(root, config, embedded);
        Box::new(move |rel| rules.ignores(rel))
    }
}

impl SourceRepositories for DiskSource {
    fn discover_embedded_repo_roots(&self, root: &Path, config: &ScanConfig) -> Vec<String> {
        source_files_git::discover_embedded_repo_roots(root, config)
    }

    fn find_unindexed_ignored_repos(&self, root: &Path, config: &ScanConfig) -> Vec<String> {
        source_files_git::find_unindexed_ignored_repos(root, config)
    }
}

impl SourceSettingsWrite for DiskSource {
    fn add_include_ignored_patterns(&mut self, root: &Path, patterns: &[String]) -> io::Result<usize> {
        crate::add_include_ignored_patterns(root, patterns)
    }
}
