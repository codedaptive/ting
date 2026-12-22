use super::include_walk::IncludeWalk;

impl IncludeWalk<'_> {
    pub(super) fn excluded(&self, rel: &str) -> bool {
        self.exclude.as_ref().is_some_and(|rules| rules.ignores(rel))
    }
}
