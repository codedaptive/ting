use std::path::Path;

use crate::file_access::path_exists;
use ::shared::FileSource;
use crate::discover::read_gitignore_patterns;
use crate::discover::read_rule_file_patterns;
use ccvcslib::Vcs;

pub(in crate::discover) fn read_git_exclude_extra_patterns(vcs: &dyn Vcs, files: &dyn FileSource, root: &Path) -> Vec<String> {
    read_rule_file_patterns(vcs.ignore_rule_files(root).unwrap_or_default(), |path| {
        path_exists(files, path).then(|| read_gitignore_patterns(files, path))
    })
}
