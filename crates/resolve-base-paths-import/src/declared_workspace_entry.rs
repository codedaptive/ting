//! `declared_workspace_entry`: the file a package's declared entry for an import lands on.

use super::built_source_of::built_source_of;
use super::indexed_target::indexed_target;
use resolve_base_model::context::ResolutionContext;
use resolve_base_packages::WorkspaceImportTargets;
use ::shared_model::Language;

/// The first declared target, in order (`exports` by condition, then the root's `main`-style fields), that the index
/// holds, or that is build output the index lacks (`dist/index.js`), read as the source it is built from
/// (`src/index.ts`). So `import`'s `./build/index.js` leads to `src/index.ts` before a custom condition's
/// `./src/browser.ts` does. `None` when none holds; the caller then tries the package's directory.
pub fn declared_workspace_entry(
    targets: &WorkspaceImportTargets,
    language: Language,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    targets.declared.iter().find_map(|target| {
        indexed_target(target, language, ctx)
            .or_else(|| built_source_of(target, &targets.package_dir, language, ctx))
    })
}
