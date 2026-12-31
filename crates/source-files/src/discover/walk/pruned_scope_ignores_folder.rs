use super::pruned_scope::PrunedScope;
use super::scope_ignores::ScopeIgnores;
use crate::discover::ignored_prefix;

impl ScopeIgnores for PrunedScope {
    fn ignores_named_folder(&self, rel: &str) -> bool {
        ignored_prefix(rel, |path| self.named.contains(path))
    }

    fn ignores_folder(&self, _: &str, key: &(String, usize)) -> bool {
        self.unnamed.contains(key) || self.ignores_named_folder(&key.0)
    }
}
