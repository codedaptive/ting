use crate::discover::walk::{ignored_prefix, ScopeIgnores};
use crate::discover::ScopeIgnore;

impl ScopeIgnores for ScopeIgnore {
    fn ignores_folder(&self, rel: &str, _: &(String, usize)) -> bool {
        ignored_prefix(rel, |path| self.ignores_before_include(path))
    }
}
