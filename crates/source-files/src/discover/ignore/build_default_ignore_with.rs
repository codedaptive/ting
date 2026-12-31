use std::path::Path;

use ::shared::{EntryKind, FileSource, GitignoreRules};
use crate::discover::default_ignore_patterns;
use crate::discover::read_git_exclude_extra_patterns;
use crate::discover::read_gitignore_patterns;
use crate::discover::DefaultIgnore;
use ccvcslib::Vcs;

pub fn build_default_ignore_with(vcs: &dyn Vcs, files: &dyn FileSource, root: &Path) -> DefaultIgnore {
    let mut project = Vec::new();
    let root_gitignore = root.join(".gitignore");
    if files.exists(&root_gitignore) {
        project.extend(read_gitignore_patterns(files, &root_gitignore));
    }
    project.extend(read_git_exclude_extra_patterns(vcs, files, root));
    let cctingignore = root.join(".cctingignore");
    if files.metadata(&cctingignore).is_ok_and(|metadata| metadata.kind == EntryKind::File) {
        project.extend(read_gitignore_patterns(files, &cctingignore));
    }
    let mut all = default_ignore_patterns();
    all.extend(project.iter().cloned());
    DefaultIgnore { rules: GitignoreRules::from_lines(&all), project_rules: Some(GitignoreRules::from_lines(&project)) }
}
