use super::MemorySource;
use source_api::{SourceDiscovery, SourceIgnore, SourceLanguage, SourceRepositories};
use source_data::ScanSkipStats;
use shared_model::ScanConfig;
use source_model::{
    defaults_only_ignore, has_git_or_index_part, ignore_lines, optional_rules, relative_path, tally_skip,
};
use std::collections::HashSet;
use std::path::Path;

impl MemorySource {
    pub(super) fn rules(&self, dir: &Path) -> Vec<String> {
        [".gitignore", ".git/info/exclude"].into_iter()
            .filter_map(|name| self.entry(&dir.join(name)).ok())
            .flat_map(|file| ignore_lines(&file.read().unwrap().0))
            .collect()
    }
}

impl SourceDiscovery for MemorySource {
    fn scan_directory_with_options(
        &self,
        root: &Path,
        config: &ScanConfig,
        mut progress: Option<&mut dyn FnMut(usize, &str)>,
        mut stats: Option<&mut ScanSkipStats>,
    ) -> Vec<String> {
        let defaults = defaults_only_ignore();
        let git = self.files.contains_key(&root.join(".git/HEAD"));
        let repos = self.discover_embedded_repo_roots(root, config);
        let project = if git {
            self.build_scope_ignore(root, config, Some(&repos))
        } else {
            self.build_default_ignore(root)
        };
        let exclude = optional_rules(&config.exclude);
        let include = optional_rules(&config.include);
        let mut accepted = Vec::new();
        let mut restored = Vec::new();
        let mut pruned = HashSet::new();
        let links = self.links.keys().filter(|path| self.entry(path).is_ok());
        for path in self.files.keys().chain(links) {
            let Some(rel) = relative_path(root, path) else { continue };
            if has_git_or_index_part(&rel, &config.index_folder) {
                continue;
            }
            // A child repository starts a new hierarchy of nested rules.
            let start = repos.iter().filter(|repo| rel.starts_with(repo.as_str()))
                .map(String::len).max().unwrap_or(0);
            let tracked = git && self.tracked.contains(path);
            let excluded = |p: &str| exclude.as_ref().is_some_and(|rules| rules.ignores(p));
            let ignored = |p: &str| {
                excluded(p)
                    || project(p)
                    || (!tracked && p.trim_end_matches('/').match_indices('/').any(|(i, _)| {
                        if i < start {
                            return false;
                        }
                        let file = root.join(&p[..i]).join(".gitignore");
                        self.entry(&file).is_ok_and(|entry| {
                            optional_rules(&ignore_lines(&entry.read().unwrap().0)).is_some_and(|r| r.ignores(&p[i + 1..]))
                        })
                    }))
            };
            let supported = self.is_source_file(root, &rel, Some(&config.overrides));
            if ignored(&rel) {
                if supported
                    && !excluded(&rel)
                    && !defaults.ignores(&rel)
                    && include.as_ref().is_some_and(|rules| rules.ignores(&rel))
                {
                    restored.push(rel);
                } else if stats.is_some() {
                    let first = rel.match_indices('/').map(|(i, _)| &rel[..=i]).find(|p| ignored(p));
                    pruned.insert(first.unwrap_or(&rel).to_owned());
                }
            } else if supported {
                accepted.push(rel);
                if let Some(report) = progress.as_deref_mut() {
                    report(accepted.len(), accepted.last().unwrap());
                }
            } else {
                tally_skip(stats.as_deref_mut(), &rel);
            }
        }
        accepted.extend(restored);
        if let Some(stats) = stats {
            stats.ignored_paths += pruned.len();
            stats.ignored_data += pruned.len();
        }
        accepted
    }
}
