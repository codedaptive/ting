use super::ColdContext;
use std::collections::HashSet;
impl ColdContext {
    pub fn declared_test_paths(&self) -> &HashSet<String> {
        &self.files.declared_test_paths
    }
}
