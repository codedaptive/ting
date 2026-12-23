use std::collections::HashSet;
use std::path::Path;

use crate::file_access::entry_kind_of;
use ::shared::{EntryKind, FileSource, FileSourceError};
use crate::discover::listed_under_other_case;
use crate::discover::optional_rules;
use crate::discover::root_relative_path;
use crate::discover::scan_directory_with;
use crate::discover::IndexAnswer;
use crate::discover::ScanConfig;
use crate::is_source_file_with;

pub fn would_index_all_with<P: AsRef<Path>>(
    vcs: &dyn ccvcslib::Vcs,
    files: &dyn FileSource,
    root: &Path,
    paths: &[P],
    config: &ScanConfig,
) -> Vec<IndexAnswer> {
    let candidates: Vec<Result<String, IndexAnswer>> =
        paths.iter().map(|path| root_relative_path(files, root, path.as_ref()).ok_or(IndexAnswer::OutsideRoot)).collect();
    let listed: HashSet<String> = if candidates.iter().any(Result::is_ok) {
        scan_directory_with(vcs, files, root, config, None, None).into_iter().collect()
    } else {
        HashSet::new()
    };
    let exclude = optional_rules(&config.exclude);
    candidates
        .into_iter()
        .map(|candidate| match candidate {
            Err(answer) => answer,
            Ok(rel) if listed.contains(&rel) => IndexAnswer::Indexed,
            Ok(rel) => match unlisted_file(files, root, &rel) {
                Some(answer) => answer,
                None if listed_under_other_case(files, root, &rel, &listed) => IndexAnswer::Indexed,
                None if exclude.as_ref().is_some_and(|rules| rules.ignores(&rel)) => IndexAnswer::Excluded,
                None if !is_source_file_with(files, &rel, Some(&config.overrides), Some(root)) => IndexAnswer::NotSource,
                None => IndexAnswer::Ignored,
            },
        })
        .collect()
}

fn unlisted_file(files: &dyn FileSource, root: &Path, rel: &str) -> Option<IndexAnswer> {
    match entry_kind_of(files, &root.join(rel)) {
        Ok(EntryKind::File) => None,
        Ok(_) | Err(FileSourceError::NotAFile) => Some(IndexAnswer::NotAFile),
        Err(_) => Some(IndexAnswer::Missing),
    }
}
