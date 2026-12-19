use super::SharedRustProject;
use crate::rust::RustMemo;
use std::sync::Arc;
impl SharedRustProject {
    pub(super) fn seed(&self, memo: &RustMemo, include_loads: bool) {
        memo.crate_map
            .put(String::new(), Arc::clone(&self.crate_map));
        memo.graph.put(String::new(), Arc::clone(&self.graph));
        memo.crate_names
            .put("project".into(), Arc::clone(&self.project_crates));
        memo.crate_names
            .put("dependencies".into(), Arc::clone(&self.dependency_crates));
        memo.files_by_dir
            .put(String::new(), Arc::clone(&self.files_by_dir));
        if include_loads {
            memo.path_loads
                .put(String::new(), Arc::clone(&self.path_loads));
        }
    }
}
