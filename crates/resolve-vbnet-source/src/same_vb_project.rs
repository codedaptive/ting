//! `same_vb_project`: whether two files are in one VB.NET project.

use resolve_base_model::context::ResolutionContext;

use crate::vb_project_of::vb_project_of;

/// Whether `a` and `b` are in the same VB.NET project, false when `a` is in none (fork `sameVbProject`,
/// vbnet-receivers.ts:637-641).
pub fn same_vb_project(a: &str, b: &str, ctx: &dyn ResolutionContext) -> bool {
    vb_project_of(a, ctx).is_some_and(|project| Some(project) == vb_project_of(b, ctx))
}
