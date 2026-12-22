pub(in crate::discover) trait ScopeIgnores {
    fn ignores_folder(&self, rel: &str, key: &(String, usize)) -> bool;
}
