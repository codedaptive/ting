use std::collections::BTreeSet;

use crate::Revision;

pub struct VcsChanges {
    pub head: Revision,
    pub dirty: Vec<String>,
    pub gone: BTreeSet<String>,
    pub targets: BTreeSet<String>,
    pub links: Vec<String>,
}
