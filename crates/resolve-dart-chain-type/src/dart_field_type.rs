//! `dart_field_type`: the type a Dart class declares a field with.

use std::sync::Arc;

use regex::Regex;

use resolve_dart_locals::dart_code_of;
use resolve_dart_chain_text::dart_simple_type_name;
use resolve_dart_scope::DART_TYPE_KINDS;
use resolve_dart_members::dart_lineage;
use crate::dart_initializer_type::dart_initializer_type;
use crate::dart_non_type_words::DART_NON_TYPE_WORDS;
use resolve_member_types::{class_member_lines, class_member_type};
use resolve_name_memo::ExactNameMemo;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{Language, Node};

/// The type the Dart class `type_name`, or the nearest type of its lineage (`dart_lineage`), declares a field `name`
/// with (fork `dartFieldType`, `name-matcher.ts:6129-6154`): its declared type (`final ProviderPointerManager
/// _pointerManager`), an abstract getter's (`ProviderElement? get _listenedElement;`, which mints no node), or what
/// the field is initialized with (`final _cache = Cache()`). The lineage is read nearest first, by a stable sort as
/// the fork's (`:6130`), so types at one depth keep the order the walk found them in.
pub(crate) fn dart_field_type(
    type_name: &str,
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
    depth: u32,
) -> Option<String> {
    let lineage = dart_lineage(type_name, ctx, memo);
    let mut owners: Vec<(&str, u32)> = lineage.iter().collect();
    owners.sort_by_key(|&(_, d)| d);
    let escaped = regex::escape(name);
    // The fork's `\w` is ASCII.
    let getter =
        cached_regex(&format!(r"(?:^|[\s;{{}}])([A-Za-z_$][0-9A-Za-z_$]*)\s*(?:<[^;{{}}=]*>)?\s*\??\s+get\s+{escaped}\s*;"))?;
    let init = cached_regex(&format!(r"(?-u:\b)(?:final|var|late)\s+{escaped}\s*="))?;
    let patterns = (getter, init);
    for (owner, _) in owners {
        for decl in ctx.get_nodes_by_name(owner) {
            if decl.language != Language::Dart || !DART_TYPE_KINDS.contains(&decl.kind) {
                continue;
            }
            if let Some(found) = declared_in(&decl, name, &patterns, r, ctx, memo, depth) {
                return found;
            }
        }
    }
    None
}

/// What the type declaration `decl` says of the field (fork `name-matcher.ts:6133-6150`): `Some(answer)` when it
/// declares it, the search ending there; `None` to go on to the next declaration. `patterns` are the abstract getter's
/// and the initialized field's, compiled once for every declaration.
fn declared_in(
    decl: &Node,
    name: &str,
    (getter, init): &(Arc<Regex>, Arc<Regex>),
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
    depth: u32,
) -> Option<Option<String>> {
    if let Some(declared) = class_member_type(decl, name, ctx) {
        return Some(dart_simple_type_name(&declared));
    }
    for (text, _) in class_member_lines(decl, ctx) {
        let written = text.contains(name).then(|| getter.captures(&text)).flatten().and_then(|m| m.get(1));
        if let Some(written) = written.filter(|w| !DART_NON_TYPE_WORDS.contains(&w.as_str())) {
            return Some(dart_simple_type_name(written.as_str()));
        }
    }
    let code = dart_code_of(&decl.file_path, ctx, memo)?;
    let from = *code.line_starts.get(usize::try_from(decl.start_line).ok()?.checked_sub(1)?)?;
    let to = usize::try_from(decl.end_line).ok().and_then(|l| code.line_starts.get(l)).copied().unwrap_or(code.text.len());
    let body = code.text.get(from..to)?;
    // The fork's `=(?![=>])`: the `=` with the byte after it checked here.
    let field = init.find_iter(body).find(|m| !matches!(body.as_bytes().get(m.end()), Some(b'=' | b'>')))?;
    let site = UnresolvedRef { file_path: decl.file_path.clone(), line: decl.start_line, column: 0, ..r.clone() };
    Some(dart_initializer_type(&code.text, from + field.end(), &site, ctx, memo, depth + 1))
}
