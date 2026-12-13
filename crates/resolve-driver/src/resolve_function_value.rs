//! `ReferenceResolver::resolve_function_value`: a `function_ref` keeps the import answer when it targets a function
//! or method (a class too in Python) and the calling JS/TS function does not bind the name itself, else the
//! function-ref matcher's; when the calling function binds the name, only a matcher target declared inside the
//! calling function is kept. A `this.<member>` name takes `this_member_fn_ref`'s answer and never reaches either.

use resolve_callbacks::resolve_function_ref;
use resolve_callbacks::this_member_fn_ref;
use crate::reference_resolver::ReferenceResolver;
use resolve_visibility::gate_language_match;
use resolve_js_bindings::is_import_shadowed_by_js_binding;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::NodeKind;

impl ReferenceResolver<'_> {
    /// A `this.<member>` `function_ref` takes `this_member_fn_ref`'s answer and nothing else: it never reaches the
    /// import or the function-ref matcher. Any other `function_ref` takes the import answer when it targets a function
    /// or method (a class too in Python), else the function-ref matcher's, which reads the run's import resolver
    /// (`type_imports`) for a JS-family name bound from a package outside the repository. When the calling function
    /// binds the imported name itself (`is_import_shadowed_by_js_binding`), the import answer is never taken and the
    /// matcher's answer is kept only when its target is declared inside the calling function: in the reference's file,
    /// starting within the lines of the reference's node. That is a declaration that shadows the import: a nested
    /// `function`, or a local bound to a function (`const f = () => …`), both function nodes. A parameter, or a local
    /// bound to a plain value, is no function node, so any other target, a same-file function declared outside the
    /// calling function included, is no answer.
    pub(crate) fn resolve_function_value(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        if r.reference_name.starts_with("this.") {
            return gate_language_match(this_member_fn_ref(r, self.ctx), r, self.ctx);
        }
        let imported = self.via_import(r);
        let shadowed = imported
            .as_ref()
            .is_some_and(|answer| is_import_shadowed_by_js_binding(answer, r, self.ctx, &self.exact));
        let fits = |answer: &ResolvedRef| {
            let kind = self.ctx.get_node_by_id(&answer.target_node_id).map(|n| n.kind);
            matches!(kind, Some(NodeKind::Function | NodeKind::Method))
                || (r.language == Language::Python && kind == Some(NodeKind::Class))
        };
        if let Some(imported) = imported.filter(|answer| !shadowed && fits(answer)) {
            return Some(imported);
        }
        let matched = gate_language_match(resolve_function_ref(r, self.ctx, &self.go, &self.type_imports), r, self.ctx);
        if !shadowed {
            return matched;
        }
        let caller = self.ctx.get_node_by_id(&r.from_node_id)?;
        matched.filter(|answer| {
            self.ctx.get_node_by_id(&answer.target_node_id).is_some_and(|n| {
                n.file_path == r.file_path && (caller.start_line..=caller.end_line).contains(&n.start_line)
            })
        })
    }
}
