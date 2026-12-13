use super::MemorySource;
use source_api::SourceDiscovery;
use source_api::SourceLanguage;
use source_data::ScanSkipStats;
use source_model::ScanConfig;
use source_model::{
    defaults_only_ignore, has_git_or_index_part, ignore_lines, optional_rules, relative_path, tally_skip, DefaultIgnore,
};
use std::collections::HashSet;
use std::path::Path;

impl MemorySource {
    pub(super) fn rules(&self, dir: &Path) -> Vec<String> {
        self.files
            .get(&dir.join(".gitignore"))
            .map_or_else(Vec::new, |(bytes, _)| ignore_lines(bytes))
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
        let project = DefaultIgnore::from_patterns(&self.rules(root));
        let exclude = optional_rules(&config.exclude);
        let include = optional_rules(&config.include);
        let mut accepted = Vec::new();
        let mut restored = Vec::new();
        let mut pruned = HashSet::new();
        for path in self.files.keys() {
            let Some(rel) = relative_path(root, path) else { continue };
            if has_git_or_index_part(&rel, &config.index_folder) {
                continue;
            }
            let excluded = |p: &str| exclude.as_ref().is_some_and(|rules| rules.ignores(p));
            let ignored = |p: &str| {
                excluded(p)
                    || project.ignores(p)
                    || p.trim_end_matches('/').match_indices('/').any(|(i, _)| {
                        let rules = self.rules(&root.join(&p[..i]));
                        optional_rules(&rules).is_some_and(|r| r.ignores(&p[i + 1..]))
                    })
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
