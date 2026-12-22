use super::pruned_scope::PrunedScope;
use super::scope_ignores::ScopeIgnores;
use crate::discover::ignored_prefix;

impl ScopeIgnores for PrunedScope {
    fn ignores_folder(&self, _: &str, key: &(String, usize)) -> bool {
        self.unnamed.contains(key) || ignored_prefix(&key.0, |path| self.named.contains(path))
    }
}
