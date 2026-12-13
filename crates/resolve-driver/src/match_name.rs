//! Wire direct language calls around ordinary name matching.

use crate::{match_reference, ReferenceResolver};
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use resolve_cpp_using::CppDeclaredMemos;
use resolve_language_api::LanguageResolver;
use resolve_visibility::gate_language_match;

impl ReferenceResolver<'_> {
    /// Explicit type calls, constructors and arity references take precedence over ordinary names.
    /// Only direct answers still need the language gate. Swift labels apply to either path.
    pub(crate) fn match_name(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        let direct: &[&dyn LanguageResolver] = &[
            &resolve_swift_labels::SwiftResolver(&self.swift),
            &resolve_qualified::ErlangResolver,
            &resolve_cpp_receiver::CppResolver(CppDeclaredMemos {
                templates: &self.cpp_templates,
                usings: &self.cpp_usings,
                bases: &self.cpp_bases,
                renames: &self.c_macro_renames,
                includers: &self.cpp_includers,
                macros: &self.cpp_macros,
                imports: &self.type_imports,
            }),
        ];
        let rule = direct.iter().find(|l| l.languages().contains(&r.language));
        let found = match rule.and_then(|l| l.direct(r, self.ctx)) {
            Some(answer) => gate_language_match(answer, r, self.ctx),
            None => match_reference(r, self.ctx, &self.swift, &self.rust, &self.exact, &self.go, &self.type_imports),
        }?;
        Some(match rule {
            Some(language) => language.finish(found, r, self.ctx),
            None => found,
        })
    }
}
