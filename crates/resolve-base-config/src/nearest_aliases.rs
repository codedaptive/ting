//! `ProjectConfig::nearest_aliases`: the aliases of the config nearest a file, below the root.

use std::rc::Rc;

use super::project_config::ProjectConfig;
use resolve_base_model::context::ResolutionContext;
use resolve_base_aliases::load_nearest_aliases;
use resolve_base_aliases::AliasMap;
use resolve_base_paths::dir_of;

impl ProjectConfig {
    /// The aliases of the tsconfig or jsconfig nearest `from_file` that declares some, below the root; `None` when
    /// there is none. Kept per directory.
    pub fn nearest_aliases(
        &self,
        ctx: &dyn ResolutionContext,
        from_file: &str,
    ) -> Option<Rc<AliasMap>> {
        let dir = dir_of(from_file).to_string();
        if let Some(hit) = self.nearest.borrow().get(&dir) {
            return hit.clone();
        }
        let found = load_nearest_aliases(ctx, from_file).map(Rc::new);
        self.nearest.borrow_mut().insert(dir, found.clone());
        found
    }
}
