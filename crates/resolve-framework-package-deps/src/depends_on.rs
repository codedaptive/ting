//! Whether a project declares a dependency (fork frameworks/package-deps.ts:121-125).

use crate::declared_dependencies::declared_dependencies;
use ::resolve_base_model::context::ResolutionContext;

/// True when any of `deps` is declared in a manifest `declared_dependencies` reads.
pub fn depends_on(ctx: &dyn ResolutionContext, deps: &[&str]) -> bool {
    let names = declared_dependencies(ctx);
    deps.iter().any(|dep| names.contains(*dep))
}
