use crate::discover::ScopeIgnore;

impl ScopeIgnore {
    pub fn ignores(&self, rel: &str) -> bool {
        if self.exclude.as_ref().is_some_and(|rules| rules.ignores(rel)) {
            return true;
        }
        if let Some(include) = &self.include {
            if !self.defaults.ignores(rel) {
                if rel.ends_with('/') {
                    if self.include_roots.iter().any(|root| root.starts_with(rel) || rel.starts_with(root.as_str())) {
                        return false;
                    }
                } else if include.ignores(rel) {
                    return false;
                }
            }
        }
        self.ignores_before_include(rel)
    }
}
