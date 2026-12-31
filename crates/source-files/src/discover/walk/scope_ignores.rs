pub(in crate::discover) trait ScopeIgnores {
    fn ignores_named_folder(&self, rel: &str) -> bool;
    fn ignores_folder(&self, rel: &str, key: &(String, usize)) -> bool;
}
