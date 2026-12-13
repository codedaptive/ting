//! `ReferenceResolver::match_name`: the name-matching strategy, Swift's type calls first.

use crate::reference_resolver::ReferenceResolver;
use resolve_cpp_receiver::match_cpp_receiver_call;
use resolve_cpp_using::CppDeclaredMemos;
use resolve_matching::gate_language_match;
use resolve_qualified::erlang_arity_name;
use resolve_qualified::match_erlang_arity;
use resolve_matching::match_reference;
use resolve_swift_labels::retarget_swift_overload;
use resolve_swift_labels::swift_call_fits_labels;
use resolve_swift_calls::is_swift_type_call;
use resolve_swift_paths::is_swift_type_path_call;
use resolve_swift_calls::resolve_swift_type_call;
use resolve_swift_calls::resolve_swift_type_path_call;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::ReferenceKind;

impl ReferenceResolver<'_> {
    /// The name match (the fork's `matchReference`). A Swift call through a type path, or a static call on a project
    /// type, is that type's member or nothing (`resolve_swift_type_path_call`, `resolve_swift_type_call`, whose
    /// overloads the call's argument labels pick). A bare Erlang `f/N` call or reference is a function of exactly that
    /// arity or nothing (`match_erlang_arity`, fork name-matcher.ts:32718-32775). A C or C++ call its receiver decides
    /// (`match_cpp_receiver_call`: a `T::T/<arity>` construction, a chained call, a typed receiver's method, a bare or
    /// `this` call's method of the caller's class) is that answer, as the fork runs those strategies before exact name
    /// (a construction in `resolveOneInner`, index.ts:1687; the rest in `matchReferenceInner`, name-matcher.ts:32866
    /// and 32932). It runs here ahead of `match_reference`'s file-path and qualified-name strategies, which the fork
    /// runs first. Qualified name answers only a name some node's qualified name ends in, and a C or C++ class,
    /// function or method's holds no `.`, `()` or `/<arity>` (a file node's is its path); file path answers only a name
    /// holding a `/` or ending in a short extension that a file node is named by, which these shapes meet only where a
    /// file is named exactly like a `recv.m` call (`cfg.h`) or a construction's arity (`0`), and the fork would link
    /// the call to that file. Every other reference, and a type call on no project type, goes to `match_reference`. The
    /// answer passes the language gate, and a Swift call's then moves to the overload its argument labels fit
    /// (`retarget_swift_overload`).
    pub(crate) fn match_name(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        self.match_name_inner(r)
            .map(|found| retarget_swift_overload(found, r, self.ctx))
    }

    /// The strategies of `match_name`, before a Swift call moves to the overload its labels fit.
    fn match_name_inner(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        let swift_call = r.language == Language::Swift
            && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls);
        if swift_call && is_swift_type_path_call(&r.reference_name) {
            let found = resolve_swift_type_path_call(r, self.ctx, &self.swift);
            return gate_language_match(found, r, self.ctx);
        }
        if swift_call && is_swift_type_call(&r.reference_name) {
            let fits = |decl: &Node| swift_call_fits_labels(r, decl, self.ctx);
            if let Some(typed) = resolve_swift_type_call(r, self.ctx, &self.swift, &fits) {
                return gate_language_match(typed, r, self.ctx);
            }
        }
        if let Some((name, arity)) = erlang_arity_name(r) {
            let found = match_erlang_arity(r, name, arity, self.ctx);
            return gate_language_match(found, r, self.ctx);
        }
        if matches!(r.language, Language::Cpp | Language::C) {
            let memos = CppDeclaredMemos {
                templates: &self.cpp_templates,
                usings: &self.cpp_usings,
                bases: &self.cpp_bases,
                renames: &self.c_macro_renames,
                includers: &self.cpp_includers,
                macros: &self.cpp_macros,
                imports: &self.type_imports,
            };
            if let Some(decided) = match_cpp_receiver_call(r, self.ctx, &memos) {
                return gate_language_match(decided, r, self.ctx);
            }
        }
        match_reference(r, self.ctx, &self.swift, &self.rust, &self.exact, &self.go, &self.type_imports)
    }
}
