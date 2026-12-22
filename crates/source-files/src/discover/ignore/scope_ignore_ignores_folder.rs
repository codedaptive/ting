use crate::discover::walk::ScopeIgnores;
use crate::discover::{ignored_prefix, ScopeIgnore};

impl ScopeIgnores for ScopeIgnore {
    fn ignores_folder(&self, rel: &str, _: &(String, usize)) -> bool {
        ignored_prefix(rel, |path| self.ignores_before_include(path))
    }
}
