//! `is_kotlin_extension_in_scope`: can the calling file see a Kotlin method found by name?

use resolve_name_memo::kotlin_file_scope;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

/// Packages every Kotlin file imports without writing it (fork `KOTLIN_DEFAULT_IMPORTS`, name-matcher.ts:9111-9114).
const KOTLIN_DEFAULT_IMPORTS: [&str; 11] = [
    "kotlin",
    "kotlin.annotation",
    "kotlin.collections",
    "kotlin.comparisons",
    "kotlin.io",
    "kotlin.ranges",
    "kotlin.sequences",
    "kotlin.text",
    "kotlin.jvm",
    "java.lang",
    "kotlin.js",
];

/// The kinds whose span puts a declaration inside something, so it is no top-level one (fork
/// `KOTLIN_ENCLOSING_KINDS`, :9115-9117).
const KOTLIN_ENCLOSING_KINDS: [NodeKind; 10] = [
    NodeKind::Class,
    NodeKind::Interface,
    NodeKind::Enum,
    NodeKind::Struct,
    NodeKind::Trait,
    NodeKind::Protocol,
    NodeKind::Module,
    NodeKind::Namespace,
    NodeKind::Function,
    NodeKind::Method,
];

/// Whether a Kotlin method found by its type's name can be called from the reference's file (fork
/// `isKotlinExtensionInScope`, name-matcher.ts:9167-9172): any node that is not a Kotlin method, or is in the calling
/// file, can; so can a member of a class in its file's package (its qualified name starts `<package>::`, the package
/// as `kotlin_file_scope` reads it). An extension, `fun Modes.hidden()` indexed as `Modes::hidden`, is top-level, so
/// only from its own package or through an import of it or its package (`is_kotlin_top_level_visible`). Both files'
/// scopes are read through `exact`.
pub(crate) fn is_kotlin_extension_in_scope(
    n: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    exact: &ExactNameMemo,
) -> bool {
    if n.language != Language::Kotlin || n.kind != NodeKind::Method || n.file_path == r.file_path {
        return true;
    }
    let owner = kotlin_file_scope(&n.file_path, ctx, exact);
    let pkg = owner.pkg.as_str();
    if !pkg.is_empty() && n.qualified_name.starts_with(&format!("{pkg}::")) {
        return true;
    }
    is_kotlin_top_level_visible(n, pkg, r, ctx, exact)
}

/// Whether a Kotlin method of another file, in package `pkg`, can be named from the call's file as a top-level
/// declaration (fork `isKotlinTopLevelVisible`, :9147-9158, whose language and same-file checks the one caller has
/// made): one inside a node of an enclosing kind (a span holding its own and larger at one end) is not judged and can;
/// else its package must be the calling file's, a star import of it, an import of `<package>.<name>`, or a default
/// import.
fn is_kotlin_top_level_visible(
    n: &Node,
    pkg: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    exact: &ExactNameMemo,
) -> bool {
    let enclosed = ctx.get_nodes_in_file(&n.file_path).iter().any(|o| {
        o.id != n.id
            && KOTLIN_ENCLOSING_KINDS.contains(&o.kind)
            && o.start_line <= n.start_line
            && o.end_line >= n.end_line
            && (o.start_line < n.start_line || o.end_line > n.end_line)
    });
    if enclosed {
        return true;
    }
    let here = kotlin_file_scope(&r.file_path, ctx, exact);
    let named = if pkg.is_empty() { n.name.clone() } else { format!("{pkg}.{}", n.name) };
    pkg == here.pkg || here.stars.contains(pkg) || here.imports.contains(&named) || KOTLIN_DEFAULT_IMPORTS.contains(&pkg)
}
