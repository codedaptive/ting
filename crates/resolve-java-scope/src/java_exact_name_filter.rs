//! `java_exact_name_filter`: the candidates a Java reference may keep in exact-name matching.

use crate::is_java_type_kind::is_java_type_kind;
use crate::java_scope_names::java_scope_names;
use crate::java_static_import_owners::java_static_import_owners;
use crate::java_supertypes_of::java_supertypes_of;
use resolve_name_memo::ExactNameMemo;
use resolve_base_text::is_plain_identifier;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;
use shared_model::ReferenceKind;
use std::cell::OnceCell;

/// Fork `javaBare` (`name-matcher.ts:14550`): a Java call by a plain name (`is_plain_identifier`).
fn is_java_bare_call(r: &UnresolvedRef) -> bool {
    r.language == Language::Java
        && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
        && is_plain_identifier(&r.reference_name)
}

/// The last segment before the final `::` of a qualified name, or `None` when it has no `::` (fork
/// `name-matcher.ts:5001-5003`).
fn owner_of(qualified_name: &str) -> Option<&str> {
    let (path, _) = qualified_name.rsplit_once("::")?;
    Some(path.rsplit_once("::").map_or(path, |(_, last)| last))
}

/// The names of the Java type declarations in `r`'s file whose lines hold it (fork `name-matcher.ts:5006-5008`).
fn enclosing_type_names(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Vec<String> {
    ctx.get_nodes_in_file(&r.file_path)
        .into_iter()
        .filter(|n| is_java_type_kind(n.kind) && n.start_line <= r.line && n.end_line >= r.line)
        .map(|n| n.name)
        .collect()
}

/// The Java branch of the fork's `matchByExactName` filter (`name-matcher.ts:14591`): `None` when it does not apply
/// to `r`, else a predicate that keeps a candidate when it returns true. A bare Java call keeps a method only when the
/// method has no owner, or its owner is imported statically by `r`'s file, or is a type around `r` or one of those
/// types' supertypes (`isJavaMethodInScope`, 5000-5019). The imports and the hierarchy are read at most once per
/// reference, and only when a method with an owner asks; the file is read through `memo`, once per resolver.
pub fn java_exact_name_filter<'a>(
    r: &'a UnresolvedRef,
    ctx: &'a dyn ResolutionContext,
    memo: &'a ExactNameMemo,
) -> Option<Box<dyn Fn(&Node) -> bool + 'a>> {
    if !is_java_bare_call(r) {
        return None;
    }
    let imported = OnceCell::new();
    let hierarchy = OnceCell::new();
    Some(Box::new(move |n: &Node| {
        let Some(owner) = owner_of(&n.qualified_name).filter(|_| n.kind == NodeKind::Method) else {
            return true;
        };
        imported
            .get_or_init(|| {
                java_static_import_owners(
                    memo.file(ctx, &r.file_path).as_deref().map_or("", |f| f.text.as_str()),
                    &r.reference_name,
                )
            })
            .contains(owner)
            || hierarchy
                .get_or_init(|| java_scope_names(enclosing_type_names(r, ctx), |name| java_supertypes_of(name, ctx)))
                .contains(owner)
    }))
}
