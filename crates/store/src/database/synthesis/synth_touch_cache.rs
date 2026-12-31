use std::collections::HashSet;

pub(in crate::database) struct SynthTouchCache {
    pub(super) endpoints: HashSet<String>,
    pub(super) registered_sites: Vec<String>,
}
