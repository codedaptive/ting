//! `ReferenceResolver::resolve_one_inner`: the strategies' answer for one reference, before the gates.

use resolve_gates::existence_name;
use resolve_go_calls::match_go_asserted_call;
use resolve_go_calls::match_go_chained_call;
use resolve_go_calls::match_go_indexed_call;
use resolve_gates::has_any_possible_match;
use resolve_gates::has_any_possible_match_ignoring_case;
use resolve_gates::is_go_stdlib_dropped_call;
use resolve_gates::is_js_built_in_or_external;
use resolve_cfml::match_cfml_component;
use resolve_cfml::match_cfml_include;
use resolve_cfml::match_lua_require;
use crate::reference_resolver::ReferenceResolver;
use resolve_cpp_lookup::is_cpp_declared_type_ref;
use resolve_cpp_using::CppDeclaredMemos;
use resolve_cpp_using::match_cpp_declared_type;
use resolve_javascript::match_js_super_call;
use resolve_visibility::gate_language_match;
use resolve_dart_scope::is_dart_chain_link;
use resolve_filters::is_objc_declared_type_ref;
use resolve_exact::match_by_exact_name;
use resolve_dart_chain_type::match_dart_chain_link;
use resolve_dart_members::match_dart_member_read;
use resolve_lua::match_lua_bare_call;
use resolve_rust_lookup::match_rust_use_bound_name;
use resolve_rust_context::RustCx;
use resolve_swift_calls::resolve_swift_qualified_supertype;
use resolve_base_model::types::is_case_insensitive_language;
use resolve_base_model::types::is_inheritance_ref;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::ReferenceKind;

impl ReferenceResolver<'_> {
    /// Try language-specific decisions before filtering by name and routing to frameworks.
    pub(crate) fn resolve_one_inner(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        if is_cpp_declared_type_ref(r, self.ctx) {
            let memos = CppDeclaredMemos {
                templates: &self.cpp_templates,
                usings: &self.cpp_usings,
                bases: &self.cpp_bases,
                renames: &self.c_macro_renames,
                includers: &self.cpp_includers,
                macros: &self.cpp_macros,
                imports: &self.type_imports,
            };
            return match_cpp_declared_type(r, self.ctx, &memos);
        }
        // Fork src/resolution/index.ts:1697-1698: an ObjC declared type is a visible type; no other strategy sees it.
        if is_objc_declared_type_ref(r) {
            let rules: &[&dyn resolve_language_api::LanguageResolver] = &[
                &resolve_objc::ObjcResolver { swift: &self.swift },
                &resolve_ts_fields::ScriptResolver {
                    swift: &self.swift, exact: &self.exact, imports: &self.type_imports,
                },
            ];
            return match_by_exact_name(r, self.ctx, rules, &self.exact, &self.go);
        }
        if let Some(answer) = match_dart_member_read(r, self.ctx, &self.exact) {
            return answer;
        }
        if is_dart_chain_link(r, self.ctx, &self.exact) {
            return match_dart_chain_link(r, self.ctx, &self.exact);
        }
        // A Go call through a type assertion (`srv.(KVServer).Range(ctx, in)`), on an indexed element
        // (`schemas[ix].ValidateBytes(data)`) or on any other receiver the extractor keeps no name for (a fluent
        // chain's later link, a call's result, a composite literal) arrives bare: it links the method Go selects on the
        // receiver's type, or nothing, never a method found by its name alone (fork `matchGoAssertedCall`,
        // `matchGoIndexedCall` and `matchGoChainedCall`, name-matcher.ts:26063, :26888, :26939, called in that order at
        // index.ts:1723-1736). The answer still passes `gate_answer`.
        if let Some(answer) = match_go_asserted_call(r, self.ctx, &self.go) {
            return answer;
        }
        if let Some(answer) = match_go_indexed_call(r, self.ctx, &self.go) {
            return answer;
        }
        if let Some(answer) = match_go_chained_call(r, self.ctx, &self.go) {
            return answer;
        }
        // A Lua `require` is its module file or nothing (fork index.ts:2070-2077); a bare Lua call through a `local`
        // alias, or to a Lua global, is decided by the fork's name matcher before any name match (name-matcher.ts:32682-32691).
        if let Some(answer) =
            match_lua_require(r, self.ctx, &self.lua).or_else(|| match_lua_bare_call(r, self.ctx, &self.lua))
        {
            return gate_language_match(answer, r, self.ctx);
        }
        // A TS/JS `super.name(…)` call in a class member links the method the class's ancestry declares, or nothing
        // (fork `matchJsSuperCall`, called at index.ts:1746-1747, before the built-in drop): `super.toString()` with
        // no project ancestor declaring it stays unresolved either way.
        if let Some(answer) = match_js_super_call(r, self.ctx, &self.type_imports) {
            return answer;
        }
        // A JS-family runtime global, library call or React hook, or a Go name through a standard-library package
        // (`fmt.Println`), is no project symbol, whatever its kind: the reference stays unresolved and no strategy,
        // exact name included, sees it (fork index.ts:1774-1778, `isBuiltInOrExternal` :3743-3771, :3830-3846).
        if is_js_built_in_or_external(r, self.ctx, &self.type_imports) || is_go_stdlib_dropped_call(r, self.ctx, &self.go)
        {
            return None;
        }
        // A CFML component path in `extends`, `implements` or `instantiates`, or a call on a construction, is the
        // component or method it names, or nothing (fork index.ts:1786-1803).
        if let Some(answer) = match_cfml_component(r, self.ctx) {
            return answer;
        }
        // A CFML include is a template file or nothing (fork index.ts:1815-1819).
        if let Some(answer) = match_cfml_include(r, self.ctx) {
            return answer;
        }
        // A bare Rust name a `use` renames, or a local binds where it is written, is what the scope says: the renamed
        // item, which no declaration carries by that name (the pre-filter would drop it), or the local (nothing).
        if let Some(bound) = match_rust_use_bound_name(
            r,
            RustCx {
                ctx: self.ctx,
                memo: &self.rust,
            },
        ) {
            return gate_language_match(bound, r, self.ctx);
        }
        // A qualified Swift inheritance entry (`class QC: Kit.Runner`) is the type its path names or nothing: no
        // declaration is named `Kit.Runner`, so the pre-filter would drop it, and a name match on the last segment
        // could only guess past the qualifier.
        if r.language == Language::Swift && is_inheritance_ref(r) && r.reference_name.contains('.')
        {
            let found = resolve_swift_qualified_supertype(r, self.ctx, &self.swift);
            return gate_language_match(found, r, self.ctx);
        }
        let admitted = self.imports.is_some_and(|i| i.admits(r, self.ctx))
            || self
                .frameworks_for(r.language)
                .iter()
                .any(|framework| framework.claims_reference(&r.reference_name));
        // Fork index.ts:1885-1893: PHP, Pascal, CFML, CFScript, CFQuery, COBOL and VB.NET names ignore case (`formatprice` calls
        // `FormatPrice`).
        let name = existence_name(r);
        if !admitted
            && !has_any_possible_match(&name, self.ctx)
            && !(is_case_insensitive_language(r.language) && has_any_possible_match_ignoring_case(&name, self.ctx))
        {
            return None;
        }
        if r.reference_kind == ReferenceKind::FunctionRef {
            return self.resolve_function_value(r);
        }
        self.resolve_framework_or_ordinary(r)
    }
}
