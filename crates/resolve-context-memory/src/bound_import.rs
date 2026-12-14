//! A single local import binding backed by a declaration in the test graph.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::driver::ImportStrategy;
use resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};

/// A dotted local spelling represents a member of a namespace import.
/// The admission flag lets a test distinguish pre-filtering from lookup.
pub struct BoundImport<'a> {
    pub file: &'a str,
    pub local: &'a str,
    pub target: &'a str,
    pub confidence: f64,
    pub admit: bool,
}

impl ImportStrategy for BoundImport<'_> {
    fn resolve_via_import(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
        if r.file_path != self.file || r.reference_name != self.local {
            return None;
        }
        let target = ctx.get_node_by_id(self.target)?;
        Some(ResolvedRef::new(r, &target.id, self.confidence, ResolvedBy::Import))
    }

    fn admits(&self, r: &UnresolvedRef, _: &dyn ResolutionContext) -> bool {
        let root = self.local.split('.').next().unwrap();
        self.admit && r.file_path == self.file && (r.reference_name == root
            || r.reference_name.strip_prefix(root).is_some_and(|rest| rest.starts_with('.')))
    }

    fn binds_namespace(&self, r: &UnresolvedRef, root: &str, _: &dyn ResolutionContext) -> bool {
        r.file_path == self.file && self.local.split_once('.').is_some_and(|(name, _)| name == root)
    }
}
