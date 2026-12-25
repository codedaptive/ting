use std::path::PathBuf;

pub(super) struct RuleFilesVcs<'a> {
    pub(super) rules: &'a [PathBuf],
}
