//! `ImportStrategy`: how the driver asks the import resolver, without depending on it.

use crate::context::ResolutionContext;
use crate::types::ResolvedRef;
use crate::types::UnresolvedRef;

/// The import resolver as the driver sees it (the fork's `resolveViaImport` and the pre-filter's import escapes).
pub trait ImportStrategy {
    /// Resolves the reference through the file's imports (and re-exports), or `None`.
    fn resolve_via_import(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
    ) -> Option<ResolvedRef>;

    /// Whether the reference must reach `resolve_via_import` even when no node carries its name: a JS path import,
    /// or a name the file imports (fork `isJsPathImportRef`, `matchesAnyImport`).
    fn admits(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool;

    /// Whether the reference's file imports `root` as a namespace (`import * as root`). A member call three or more
    /// names deep goes through the import only then (`z.coerce.number()` after `import * as z`). Default: no.
    fn binds_namespace(
        &self,
        _r: &UnresolvedRef,
        _root: &str,
        _ctx: &dyn ResolutionContext,
    ) -> bool {
        false
    }
}
