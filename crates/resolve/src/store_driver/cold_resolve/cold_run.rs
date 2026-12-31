use super::SharedRustProject;
use crate::driver::ReferenceResolver;
use ::resolve_base::{context::ColdContext, import_resolver::JsImportResolver};
use ::shared::UnresolvedReference;
pub(super) struct ColdRun<'a> {
    pub(super) ctx: &'a ColdContext,
    pub(super) project: Option<SharedRustProject>,
    pub(super) prereqs: Vec<UnresolvedReference>,
    pub(super) dependents: Vec<UnresolvedReference>,
    pub(super) batch_size: usize,
}
impl ColdRun<'_> {
    pub(super) fn resolver<'a>(&'a self, imports: &'a JsImportResolver) -> ReferenceResolver<'a> {
        let resolver = ReferenceResolver::new(self.ctx).with_imports(imports);
        if let Some(project) = &self.project {
            project.seed(resolver.rust_memo(), true);
        }
        resolver
    }
}
