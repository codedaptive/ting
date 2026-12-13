//! `cpp_lacks_method`: whether a C++ class without a method of a name surely has none.

use std::collections::HashSet;
use std::sync::LazyLock;

use resolve_cpp_templates::cpp_base_clause;
use resolve_cpp_templates::CppBaseMemo;
use resolve_cpp_using::CppDeclaredMemos;
use resolve_cpp_syntax::cpp_type_segments;
use resolve_cpp_templates::is_cpp_class;
use resolve_cpp_syntax::split_cpp_top_level;
use crate::is_cpp_library_type::is_cpp_library_type;
use resolve_base_model::context::{file_lines, ResolutionContext};
use shared_model::Node;
use regex::Regex;

/// How many bases deep the walk follows, as deep as `cpp_method_of` looks (fork `cppBasesKnown`'s `depth >= 4`,
/// name-matcher.ts:18651).
const MAX_BASE_DEPTH: usize = 4;

/// The access and `virtual` words a base clause writes before a base, each read as a space (fork
/// `cppBaseSpecifiers`, name-matcher.ts:19760). `\b` is ASCII, as JavaScript's is.
static ACCESS: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?-u:\b)(?:public|protected|private|virtual)(?-u:\b)").ok());

/// How many bases `decl`'s base clause writes that are no standard-library type (fork `cppBaseSpecifiers` filtered
/// by `isCppLibraryType`, name-matcher.ts:18649 and 19745-19765). A base that is no plain type name (`decltype(…)`)
/// counts.
fn project_bases_written(decl: &Node, ctx: &dyn ResolutionContext) -> Option<usize> {
    let access = ACCESS.as_ref()?;
    let Some(clause) = file_lines(ctx, &decl.file_path).and_then(|lines| cpp_base_clause(decl, &lines)) else {
        return Some(0);
    };
    let library = |spec: &str| {
        cpp_type_segments(spec).is_some_and(|(names, _)| is_cpp_library_type(&names.join("::")))
    };
    Some(
        split_cpp_top_level(&clause)
            .iter()
            .map(|part| access.replace_all(part, " ").trim().to_owned())
            .filter(|spec| !spec.is_empty() && !library(spec))
            .count(),
    )
}

/// Whether every base the class `cls` (a qualified name) writes, and every base of those, is one `CppBaseMemo` finds
/// as a class or a standard-library type; past `MAX_BASE_DEPTH`, whether it writes none (fork `cppBasesKnown`,
/// name-matcher.ts:18642-18657). Each class is walked once.
fn bases_known(cls: &str, ctx: &dyn ResolutionContext, bases: &CppBaseMemo, depth: usize, seen: &mut HashSet<String>) -> bool {
    if !seen.insert(cls.to_owned()) {
        return true;
    }
    let found = bases.bases(cls, ctx);
    for decl in ctx.get_nodes_by_qualified_name(cls).iter().filter(|n| is_cpp_class(n)) {
        let Some(written) = project_bases_written(decl, ctx) else {
            return false;
        };
        let unknown = if depth >= MAX_BASE_DEPTH { found.len() + written > 0 } else { written > found.len() };
        if unknown {
            return false;
        }
    }
    found.iter().all(|base| bases_known(base, ctx, bases, depth + 1, seen))
}

/// Whether the C++ class `cls`, having no method of a name of its own or through its bases, surely has none (fork
/// `cppLacksMethod`, name-matcher.ts:18630-18632): it is no class template, whose specializations may declare members
/// the template does not, and every base on the way is known (`bases_known`), since a base the project does not link
/// may declare any method.
pub(crate) fn cpp_lacks_method(cls: &Node, ctx: &dyn ResolutionContext, memos: &CppDeclaredMemos) -> bool {
    memos.templates.parameters(cls, ctx).is_empty()
        && bases_known(&cls.qualified_name, ctx, memos.bases, 0, &mut HashSet::new())
}
