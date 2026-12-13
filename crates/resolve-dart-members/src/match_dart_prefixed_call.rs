//! `match_dart_prefixed_call`: a Dart call through an import prefix.

use resolve_dart_locals::dart_prefixed_call_site;
use resolve_dart_library::dart_import_prefixes;
use resolve_dart_lexer::is_word_char;
use crate::dart_prefixed_decls::dart_prefixed_decls;
use crate::is_dart_name_hidden::is_dart_name_hidden;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use shared_model::{EdgeKind, Language, ReferenceKind};

/// A Dart call through an import prefix (fork `matchDartPrefixedCall`, `name-matcher.ts:5261-5281`, dispatched for
/// Dart `calls` at :32803-32809): `http.get(…)` after `import '…' as http;` calls the one top-level declaration
/// named `get` the imports written with `http` bring in (`dart_prefixed_decls`), at 0.9 by import (`Some(Some(_))`),
/// or has no edge (`Some(None)`); never a member found by its name. None (left to the other strategies) when the name
/// is not `<prefix>.<name>` for an import prefix of the file, or a parameter, local or member named like the prefix
/// hides it at the call (`is_dart_name_hidden`). A reference not written `prefix.name(…)`
/// (`dart_prefixed_call_site`; `const p.Box.named()` arrives as `p.named`) has no edge.
pub fn match_dart_prefixed_call(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Option<Option<ResolvedRef>> {
    if r.language != Language::Dart || r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) {
        return None;
    }
    let (prefix, name) = member_read(&r.reference_name)?;
    if !dart_import_prefixes(&r.file_path, ctx, memo).contains(prefix) {
        return None;
    }
    let Some(at) = dart_prefixed_call_site(r, prefix, name, ctx, memo) else {
        return Some(None);
    };
    if is_dart_name_hidden(prefix, r, at, ctx, memo) {
        return None;
    }
    match dart_prefixed_decls(prefix, name, r, ctx, memo).as_slice() {
        [only] => Some(Some(ResolvedRef::new(r, &only.id, 0.9, ResolvedBy::Import))),
        _ => Some(None),
    }
}

/// The two words of `<word>.<word>` (fork `DART_MEMBER_READ`, `name-matcher.ts:6353`).
fn member_read(name: &str) -> Option<(&str, &str)> {
    let (prefix, member) = name.split_once('.')?;
    (is_word(prefix) && is_word(member)).then_some((prefix, member))
}

/// The fork's `[A-Za-z_$][\w$]*`.
fn is_word(word: &str) -> bool {
    word.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_' || c == '$') && word.bytes().all(is_word_char)
}
