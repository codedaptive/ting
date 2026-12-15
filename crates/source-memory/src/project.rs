use crate::MemorySource;
use source_api::{IgnoreMatcher, SourceIgnore, SourceRepositories};
use shared_model::ScanConfig;
use source_model::{
    defaults_only_ignore, has_git_or_index_part, optional_rules, relative_path, DefaultIgnore, ScopeIgnore,
};
use std::path::Path;

impl SourceIgnore for MemorySource {
    fn build_default_ignore(&self, root: &Path) -> IgnoreMatcher {
        let rules = DefaultIgnore::from_patterns(&self.rules(root));
        Box::new(move |rel| rules.ignores(rel))
    }

    fn build_scope_ignore(&self, root: &Path, config: &ScanConfig, embedded: Option<&[String]>) -> IgnoreMatcher {
        let repos = embedded.map_or_else(|| self.discover_embedded_repo_roots(root, config), <[_]>::to_vec);
        let rules = |path: &Path| DefaultIgnore::from_patterns(&self.rules(path));
        let nested = repos
            .into_iter()
            .map(|rel| {
                let matcher = rules(&root.join(&rel));
                (rel, matcher)
            })
            .collect();
        let scope = ScopeIgnore::new(config, rules(root), nested, []);
        Box::new(move |rel| scope.ignores(rel))
    }
}

impl MemorySource {
    // A .git/HEAD entry marks a repository in the stand-in.
    fn repositories(&self, root: &Path, config: &ScanConfig, skipped: bool) -> Vec<String> {
        if !self.files.contains_key(&root.join(".git/HEAD")) {
            return Vec::new();
        }
        let defaults = defaults_only_ignore();
        let project = self.build_default_ignore(root);
        let opt_in = optional_rules(&config.include_ignored);
        self.files
            .keys()
            .filter_map(|path| relative_path(root, path))
            .filter_map(|path| path.strip_suffix(".git/HEAD").map(str::to_owned))
            .filter(|rel| {
                rel.ends_with('/') && !defaults.ignores(rel) && !has_git_or_index_part(rel, &config.index_folder)
            })
            .filter(|rel| (project(rel) && !opt_in.as_ref().is_some_and(|rules| rules.ignores(rel))) == skipped)
            .take(if skipped {
                source_data::UNINDEXED_IGNORED_REPO_HINT_CAP
            } else {
                usize::MAX
            })
            .collect()
    }
}

impl SourceRepositories for MemorySource {
    fn discover_embedded_repo_roots(&self, root: &Path, config: &ScanConfig) -> Vec<String> {
        self.repositories(root, config, false)
    }

    fn find_unindexed_ignored_repos(&self, root: &Path, config: &ScanConfig) -> Vec<String> {
        self.repositories(root, config, true)
    }
}
