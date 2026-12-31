use std::collections::BTreeMap;

use super::commit_file::CommitFile;

pub(super) struct CommitListing {
    pub files: BTreeMap<String, CommitFile>,
    pub links: BTreeMap<String, String>,
}
