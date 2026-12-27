use std::collections::BTreeMap;

use ccvcslib::RevisionEntry;

pub(crate) type RevisionEntries = BTreeMap<Vec<u8>, RevisionEntry>;
