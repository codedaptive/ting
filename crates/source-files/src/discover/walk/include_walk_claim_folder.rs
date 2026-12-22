use super::include_reaches_below::include_reaches_below;
use super::include_walk::IncludeWalk;

impl IncludeWalk<'_> {
    pub(super) fn claim_folder(&self, rel: &str, key: &(String, usize)) -> bool {
        !self.scope.ignores_folder(rel, key) || include_reaches_below(&self.config.include, rel)
    }
}
