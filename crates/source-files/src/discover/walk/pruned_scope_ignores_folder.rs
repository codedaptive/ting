use super::ignored_prefix::ignored_prefix;
use super::pruned_scope::PrunedScope;
use super::scope_ignores::ScopeIgnores;

impl ScopeIgnores for PrunedScope {
    fn ignores_folder(&self, _: &str, key: &(String, usize)) -> bool {
        self.unnamed.contains(key) || ignored_prefix(&key.0, |path| self.named.contains(path))
    }
}
