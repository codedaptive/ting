//! `php_this_property_call`: a PHP call through a property of `$this`, `$this->prop->method()`.

use resolve_method_on_type::TypeSearch;
use resolve_receiver_words::is_word;
use resolve_local_types::infer_local_receiver_type;
use resolve_method_on_type::resolve_method_on_type;
use resolve_php::php_type_method;
use resolve_php::php_type_qn;
use resolve_type_memo::SwiftMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};

/// The decided answer for a reference named `this->prop.method` (fork `matchMethodCall`, name-matcher.ts:24428-24446),
/// `None` for any other name: the property's type (`infer_local_receiver_type`) decides alone, so no guess by name
/// follows. No type read: `Some(None)`. The method the PHP type named in the file has or reaches (`php_type_qn`,
/// `php_type_method`) at 0.9 as an instance method; else `resolve_method_on_type` on the type as written, at 0.9. The
/// fork passes that lookup the file's import of the type (`importedFqnOf`, :21065-21072), but a PHP import's source
/// (`[\w\\]+`, import-resolver.ts:2450-2470) holds no `.`, and the fork's other use of it (a path ending
/// `<source>.java`, name-matcher.ts:16462-16476) names no PHP file, so it changes no PHP answer and is not read.
pub(crate) fn php_this_property_call(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
) -> Option<Option<ResolvedRef>> {
    let rest = r.reference_name.strip_prefix("this->")?;
    let (property, method) = rest.split_once('.')?;
    if !is_word(property) || !is_word(method) {
        return None;
    }
    let receiver = &r.reference_name[..r.reference_name.len() - method.len() - 1];
    let Some(inferred) = infer_local_receiver_type(receiver, r, ctx) else {
        return Some(None);
    };
    if let Some(Some(found)) = php_type_method(&php_type_qn(&inferred, &r.file_path, ctx), method, ctx) {
        return Some(Some(ResolvedRef::new(r, &found.id, 0.9, ResolvedBy::InstanceMethod)));
    }
    Some(resolve_method_on_type(&inferred, method, r, ctx, TypeSearch { memo: swift, resolver: None }, 0.9, ResolvedBy::InstanceMethod))
}
