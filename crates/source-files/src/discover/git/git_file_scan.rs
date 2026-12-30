use super::GitUnnamed;
use crate::discover::UniquePaths;
use ::shared::{FileSource, GitignoreRules};
use ccvcslib::Vcs;

pub(in crate::discover) struct GitFileScan<'a> {
    pub(super) vcs: &'a dyn Vcs,
    pub(super) files: &'a dyn FileSource,
    pub(super) include_ignored: Option<&'a GitignoreRules>,
    pub(super) folder: &'a str,
    pub(super) paths: &'a mut UniquePaths,
    pub(super) unnamed: &'a mut Vec<GitUnnamed>,
    pub(super) embedded_roots: &'a mut Vec<String>,
}
