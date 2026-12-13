//! Receiver and scope decisions for Script.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use resolve_language_api::{LanguageResolver, Searches};
use shared_model::Language;
use resolve_receiver_words::split_method_ref;
use resolve_written_receiver::is_browser_host_global;
use resolve_literal_holder::match_object_path_member;
use crate::match_new_receiver_call;
use resolve_base_resolver::JsImportResolver;
use shared_model::{EdgeKind, ReferenceKind};
/// Select the searches used by Script references.
pub struct ScriptResolver<'a> {
    pub exact: &'a resolve_name_memo::ExactNameMemo,
    pub swift: &'a resolve_type_memo::SwiftMemo,
    pub imports: &'a resolve_base_resolver::JsImportResolver,
}

impl LanguageResolver for ScriptResolver<'_> {
    fn languages(&self) -> &[Language] {
        &[Language::Typescript, Language::Javascript, Language::Tsx, Language::Jsx, Language::Arkts, Language::Vue, Language::Svelte, Language::Astro]
    }

    fn receiver(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext, search: &Searches<'_>) -> Option<ResolvedRef> {
        if matches!(r.language, Language::Arkts | Language::Vue | Language::Svelte | Language::Astro) {
            return object_literal_receiver(r, ctx, self.imports, search);
        }
        if r.reference_name.starts_with("new ") && r.reference_name.contains("().") {
            return match_new_receiver_call(r, ctx, self.swift, self.imports);
        }
        match js_typed_receiver(r, ctx, search) {
            Some(answer) => answer,
            None => js_object_literal_call(r, ctx, self.imports)
                .or_else(search.class)
                .or_else(|| {
                    let (owner, method, dotted) = split_method_ref(&r.reference_name)?;
                    (search.guess)(owner, method, dotted)
                }),
        }
    }

    fn before_name(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> resolve_language_api::Decision {
        use resolve_language_api::Decision;
        crate::match_arkui_attribute::match_arkui_attribute(r, ctx)
            .map_or(Decision::NotApplicable, Decision::Answer)
    }

    fn priority(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<Option<ResolvedRef>> {
        let (field, method) = crate::ts_this_field_parts(&r.reference_name, r.language)?;
        Some(crate::match_ts_this_field_call(field, method, r, ctx, self.imports, &self.exact.ts_field))
    }

    fn name_rules<'a>(&'a self, r: &'a UnresolvedRef, ctx: &'a dyn ResolutionContext,
                      fuzzy: bool) -> resolve_language_api::NameRules<'a> {
        if fuzzy || !resolve_call_syntax::is_js_family(r.language)
            || !resolve_name_memo::is_receiver_less_call(r, ctx, self.exact) {
            return Default::default();
        }
        let bound = std::cell::OnceCell::new();
        resolve_language_api::NameRules {
            admits: Some(Box::new(move |n| n.file_path == r.file_path || !*bound.get_or_init(|| {
                resolve_js_bindings::is_js_locally_bound(&r.reference_name, &r.file_path, ctx, self.exact)
            }))),
            order: None,
        }
    }

    fn importable(&self, node: &shared_model::Node, ctx: &dyn ResolutionContext) -> bool {
        !resolve_js_bindings::is_sealed_module(node, ctx, self.exact)
    }

    fn reachable(&self, node: &shared_model::Node, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
        resolve_js_bindings::is_cross_file_reachable(node, r, ctx, self.exact)
    }

    fn scope(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<Vec<String>> {
        resolve_import_scope::is_js_out_of_repo_ref(r, ctx, self.imports, self.exact)
    }

    fn imported(&self, owner: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
        crate::is_imported_module_receiver::is_imported_module_receiver(owner, r, ctx, self.imports)
    }

    fn binds(&self, owner: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
        resolve_javascript::is_import_binding(owner, r, ctx, self.imports)
    }

    fn type_site(&self, owner: &str, name: &str, r: &UnresolvedRef,
                 ctx: &dyn ResolutionContext) -> Option<(Option<String>, bool)> {
        crate::js_pin::js_pin(owner, name, r, ctx, self.imports)
    }
}


/// A TypeScript, JavaScript, TSX or JSX dotted call's decided answer: `Some(None)` for a browser host global's call,
/// else what `typed_receiver_call` decides; `None` leaves the call open.
fn js_typed_receiver(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    search: &Searches<'_>,
) -> Option<Option<ResolvedRef>> {
    let (receiver, method, dotted) = split_method_ref(&r.reference_name)?;
    if !dotted {
        return None;
    }
    if is_browser_host_call(receiver, r, ctx) {
        return Some(None);
    }
    (search.typed)(receiver, method)
}

/// Whether `r` is a call whose dotted receiver is a browser host object the file neither binds nor imports
/// (`is_browser_host_global`, fork :24479): such a call takes no receiver match.
fn is_browser_host_call(receiver: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && is_browser_host_global(receiver, r, ctx)
}

/// The receiver step of ArkTS and of Vue, Svelte and Astro components, the object-literal languages outside
/// TypeScript, JavaScript, TSX and JSX (fork `OBJECT_LITERAL_LANGUAGES`, :15396): a dotted call on a browser host
/// object takes no receiver match (:24479; ArkTS is no JS-family language there, so it never stops here); else the
/// object-literal holder's member (`js_object_literal_call`, :25082-25086); else `match_class_method`. Unlike
/// TypeScript, JavaScript, TSX and JSX, they take no constructor receiver, typed-receiver step or receiver-name guesses.
fn object_literal_receiver(r: &UnresolvedRef, ctx: &dyn ResolutionContext, imports: &JsImportResolver, search: &Searches<'_>) -> Option<ResolvedRef> {
    match split_method_ref(&r.reference_name) {
        Some((receiver, _, true)) if is_browser_host_call(receiver, r, ctx) => None,
        _ => js_object_literal_call(r, ctx, imports).or_else(search.class),
    }
}

/// A dotted call of a language with object literals (`is_object_literal_language`) whose receiver holds no `.`,
/// reaching the member of an object-literal holder the call can see (`match_object_path_member`); `None` for any
/// other call, and for a holder without the member (fork matchMethodCall :25082-25086).
fn js_object_literal_call(r: &UnresolvedRef, ctx: &dyn ResolutionContext, imports: &JsImportResolver) -> Option<ResolvedRef> {
    let (receiver, method, dotted) = split_method_ref(&r.reference_name)?;
    if !dotted || receiver.contains('.') {
        return None;
    }
    match_object_path_member(receiver, method, r, ctx, imports).flatten()
}
