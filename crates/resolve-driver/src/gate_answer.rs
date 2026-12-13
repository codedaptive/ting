//! `ReferenceResolver::gate_answer`: the gates every strategy's answer passes.

use resolve_gates::gate_dart_self_reference;
use resolve_gates::gate_define_target;
use crate::reference_resolver::ReferenceResolver;
use resolve_dart_locals::gate_dart_local;
use resolve_js_bindings::is_import_shadowed_by_js_binding;
use resolve_swift_calls::gate_swift_type_target;
use resolve_base_generics::gate_type_parameter;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;

impl ReferenceResolver<'_> {
    /// `found` passed through the gates every answer obeys, in this order (fork `index.ts:1617-1636`): the imports
    /// target gate, the `#define` target gate, the Go target-kind gate, Swift type visibility, generic parameters, Dart
    /// parameters and locals, Rust scope and the Dart self-reference drop; then, as `index.ts:1652` does after them, an
    /// import's answer for a name the calling JS/TS function binds itself in scope is dropped
    /// (`is_import_shadowed_by_js_binding`).
    pub(crate) fn gate_answer(&self, found: Option<ResolvedRef>, r: &UnresolvedRef) -> Option<ResolvedRef> {
        let found = gate_define_target(self.gate_imports_target(found, r), r, self.ctx);
        let found = self.gate_go_target_kind(found, r);
        let found = gate_swift_type_target(found, r, self.ctx, &self.swift);
        let found = gate_type_parameter(found, r, self.ctx, &self.type_parameters);
        let found = gate_dart_local(found, r, self.ctx, &self.exact);
        gate_dart_self_reference(self.gate_rust_scope(found, r), r).filter(|answer| {
            answer.resolved_by != ResolvedBy::Import || !is_import_shadowed_by_js_binding(answer, r, self.ctx, &self.exact)
        })
    }
}
