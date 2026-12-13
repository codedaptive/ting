//! `lookup_segments`: what a written C++ name declares, looked up a segment at a time.

use crate::cpp_declared::CppDeclared;
use crate::cpp_lookup::CppLookup;
use crate::declared_in::declared_in;
use crate::member_of::member_of;
use crate::type_declarations::type_declarations;

/// `name` looked up unqualified from `scopes`, innermost first; a class scope includes its bases (fork
/// `lookupUnqualified`, cpp-type-aliases.ts:600-614).
fn lookup_unqualified(name: &str, scopes: &[String], lookup: &CppLookup) -> Option<CppDeclared> {
    let named = type_declarations(name, lookup);
    if named.is_empty() {
        return None;
    }
    scopes.iter().find_map(|scope| match scope.as_str() {
        "" => declared_in("", name, &named),
        _ => member_of(scope, name, &named, lookup),
    })
}

/// The longest spelled prefix of `names` (at least two segments) some scope of `scopes` declares, innermost scope
/// first, and how many segments it took. Namespaces are not indexed, so `detail::buffer_t` from inside `fmt` is found
/// by its spelling (fork `lookupSegments`, cpp-type-aliases.ts:810-823).
fn spelled_prefix(
    names: &[String],
    scopes: &[String],
    lookup: &CppLookup,
) -> (Option<CppDeclared>, usize) {
    for taken in (2..=names.len()).rev() {
        let last = &names[taken - 1];
        let named = type_declarations(last, lookup);
        let prefix = names[..taken - 1].join("::");
        let found = scopes.iter().find_map(|scope| match scope.as_str() {
            "" => declared_in(&prefix, last, &named),
            _ => declared_in(&format!("{scope}::{prefix}"), last, &named),
        });
        if found.is_some() {
            return (found, taken);
        }
    }
    (None, 2)
}

/// What `names` (a written name's segments) declares, looked up from `scopes` (innermost first), and how many of its
/// segments that took: the first segment unqualified, else the longest spelled prefix, then a class's members a
/// segment at a time; a walk ends on anything but a class (fork `lookupSegments`, cpp-type-aliases.ts:801-829).
pub(crate) fn lookup_segments(
    names: &[String],
    scopes: &[String],
    lookup: &CppLookup,
) -> (Option<CppDeclared>, usize) {
    let (mut found, mut next) = (lookup_unqualified(&names[0], scopes, lookup), 1);
    if found.is_none() && names.len() > 1 {
        (found, next) = spelled_prefix(names, scopes, lookup);
    }
    while let (Some(CppDeclared::Class(cls)), true) = (&found, next < names.len()) {
        let member = member_of(cls, &names[next], &type_declarations(&names[next], lookup), lookup);
        found = member;
        next += 1;
    }
    (found, next)
}
