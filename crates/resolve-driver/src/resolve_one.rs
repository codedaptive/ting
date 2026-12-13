//! `ReferenceResolver::resolve_one`: resolve one reference.

use resolve_pascal_calls::{gate_pascal_call, pascal_built_in_answer};
use resolve_pascal_parenless::{is_pascal_parenless_ref, match_parenless_ref};
use resolve_run_scope::RunScope;
use crate::reference_resolver::ReferenceResolver;
use resolve_rust_context::RustCx;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;

impl ReferenceResolver<'_> {
    /// Resolves one reference (the fork's `resolveOneIn`): the strategies' answer, then the gates
    /// every answer obeys. It runs in this resolver's run (`RunScope`), so the per-thread memos of
    /// the run answer it. Rust receiver chains normalize before any strategy or gate; the returned
    /// edge retains the original reference spelling. A parenless Pascal name (`{call@TFoo}.Before`)
    /// is answered by `match_parenless_ref` alone and never reaches the strategies of
    /// `resolve_one_inner`, as the fork answers it ahead of them after only its four C++ and
    /// Objective-C checks (index.ts:1687-1698, Pascal at :1703). Any other Pascal built-in or
    /// standard unit's name is answered by `pascal_built_in_answer` alone: written as a bare call,
    /// it links what the fork's System or nested step links, if anything (index.ts:1707, :1711);
    /// otherwise it links nothing, as the fork drops it (index.ts:1774-1778, :3852-3862). Every
    /// answer, those too, passes the gates of `gate_answer`; a Pascal `calls` answer then passes
    /// `gate_pascal_call` (fork index.ts:1666). The fork runs that gate before alias forwarding and
    /// its language gate, the port after `gate_answer`.
    pub fn resolve_one(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        let _run = RunScope::enter(self.run);
        if let Some(by_name) = resolve_rust_call_shape::rust_chained_call_by_name(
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
        } else {
            self.resolve_one_inner(r)
        };
        gate_pascal_call(self.gate_answer(found, r), r, self.ctx, &self.pascal)
    }
}
