//! `cpp_using_lookup`: a C++ declared type found through what its file writes before it, then the global scope.

use resolve_cpp_lookup::CppLookup;
use resolve_cpp_lookup::cpp_type_named;
use resolve_cpp_syntax::CppUsing;
use resolve_cpp_syntax::CppUsingKind;
use crate::cpp_using_memo::CppUsingMemo;
use shared_text::is_js_whitespace as is_js_space;
use shared_model::Node;

/// The length of `written`'s first segment as the fork's `/^\s*(?:::\s*)?[A-Za-z_]\w*/` matches it, a leading `::`
/// and white space included; 0 when it does not match.
fn first_segment_len(written: &str) -> usize {
    let identifier_end = |from: usize| {
        let rest = &written[from..];
        let first_ok = rest.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_');
        first_ok.then(|| {
            from + rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(rest.len())
        })
    };
    let lead = written.len() - written.trim_start_matches(is_js_space).len();
    let qualified = written[lead..].strip_prefix("::").map(|rest| {
        written.len() - rest.trim_start_matches(is_js_space).len()
    });
    qualified.and_then(identifier_end).or_else(|| identifier_end(lead)).unwrap_or(0)
}

/// `spelled` looked up from `scopes`, or from the global scope alone when it starts with `::`; a name that names no
/// particular type is a miss (the fork's `lookUp`, cpp-supertypes.ts:287-290).
fn look_up(spelled: &str, scopes: &[String], lookup: &CppLookup) -> Option<Node> {
    let global = [String::new()];
    let from = if spelled.starts_with("::") { &global[..] } else { scopes };
    cpp_type_named(spelled, from, lookup).flatten()
}

/// What `written` (its `segments`, `global` when written from the global scope) names through the `using`s and
/// namespace aliases the holder's file writes on lines before the reference's, the nearest first, each standing for
/// the name's first segment with the rest as written, then from the global scope (fork `lookUpCppClass`,
/// cpp-supertypes.ts:282-316, with `site.declared`): for a qualified name, a namespace alias of the first segment, the
/// file's own before the project's; then, short of a global name, the nearest `using a::B;` of the first segment, which
/// decides alone (a miss: the file says where the name comes from, and it is nothing the project declares); each
/// `using namespace P;`; the global scope. `scopes` are the holder's, innermost first, the global one last. None when none of them
/// finds it; `Some(None)` for no edge.
pub(crate) fn cpp_using_lookup(
    written: &str,
    segments: &[String],
    global: bool,
    scopes: &[String],
    usings: &CppUsingMemo,
    lookup: &CppLookup,
) -> Option<Option<Node>> {
    let records = usings.usings(lookup.file, lookup.ctx);
    let prior: Vec<&CppUsing> =
        records.iter().rev().filter(|u| u.line < lookup.line as usize).collect();
    let first = &segments[0];
    let after = &written[first_segment_len(written)..];
    if segments.len() > 1 {
        let local = prior.iter().find(|u| u.kind == CppUsingKind::Alias && &u.name == first);
        let target = local.map(|u| u.path.clone());
        let target = target.or_else(|| usings.namespace_aliases(lookup.ctx).get(first).cloned());
        if let Some(hit) = target.and_then(|path| look_up(&format!("{path}{after}"), scopes, lookup)) {
            return Some(Some(hit));
        }
    }
    if global {
        return None;
    }
    let declaration = prior.iter().find(|u| u.kind == CppUsingKind::Declaration && &u.name == first);
    if let Some(u) = declaration {
        return Some(look_up(&format!("{}{after}", u.path), scopes, lookup));
    }
    let mut directives = prior.iter().filter(|u| u.kind == CppUsingKind::Directive);
    if let Some(hit) =
        directives.find_map(|u| look_up(&format!("{}::{written}", u.path), scopes, lookup))
    {
        return Some(Some(hit));
    }
    cpp_type_named(written, &[String::new()], lookup)
}
