//! Rebuild a file worker's framework resolvers from the run's detected names.

use std::sync::Arc;

use ::resolve_frameworks::FrameworkRegistry;
use resolve_framework_api::FrameworkResolver;

/// Keep registry order, as the fork's worker `frameworkNames` handoff does
/// (`4fdda779`, `src/extraction/index.ts`:2618-2622). Names cross the pool because resolvers are not `Send + Sync`.
pub fn frameworks_named(names: &[String]) -> Vec<Arc<dyn FrameworkResolver>> {
    FrameworkRegistry::default()
        .all()
        .into_iter()
        .filter(|resolver| names.iter().any(|name| name == resolver.name()))
        .collect()
}
