//! `ProjectConfig::workspace`: the project's workspace packages.

use super::project_config::ProjectConfig;
use resolve_base_model::context::ResolutionContext;
use resolve_base_packages::load_workspace_packages;
use resolve_base_packages::WorkspacePackages;

impl ProjectConfig {
    /// The workspace packages (npm, yarn, bun and pnpm workspaces, ohpm and path dependencies), or `None` for a
    /// single-package project.
    pub fn workspace(&self, ctx: &dyn ResolutionContext) -> Option<&WorkspacePackages> {
        self.workspace
            .get_or_init(|| load_workspace_packages(ctx))
            .as_ref()
    }
}
