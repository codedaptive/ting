use super::pascal::{
    gate_pascal_call, is_pascal_parenless_ref, match_parenless_ref, pascal_built_in_answer,
};
use super::resolve_python_runtime_global::resolve_python_runtime_global;
use super::run_scope::RunScope;
use super::ReferenceResolver;
use crate::rust::RustCx;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;

impl ReferenceResolver<'_> {
    pub fn resolve_one(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        let _run = RunScope::enter(self.run);
        if let Some(by_name) = crate::rust::receivers::rust_chained_call_by_name(
            r,
            RustCx {
                ctx: self.ctx,
                memo: &self.rust,
            },
        ) {
            return self.resolve_one(&by_name).map(|mut found| {
                found.original = r.clone();
                found
            });
        }
        let found = if is_pascal_parenless_ref(r) {
            match_parenless_ref(r, self.ctx, &self.pascal)
        } else if let Some(answer) = pascal_built_in_answer(r, self.ctx, &self.pascal) {
            answer
        } else if let Some(answer) = resolve_python_runtime_global(r, self.ctx) {
            answer
        } else {
            self.resolve_one_inner(r)
        };
        gate_pascal_call(self.gate_answer(found, r), r, self.ctx, &self.pascal)
    }
}
