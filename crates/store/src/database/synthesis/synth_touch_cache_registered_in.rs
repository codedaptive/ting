use super::SynthTouchCache;

impl SynthTouchCache {
    pub(super) fn registered_in(&self, path: &str) -> bool {
        let prefix = format!("{path}:");
        let first = self.registered_sites.partition_point(|site| site < &prefix);
        self.registered_sites.get(first).is_some_and(|site| site.starts_with(&prefix))
    }
}
