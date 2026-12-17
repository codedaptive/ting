//! `resolve_jvm_import`: a Java or Kotlin import through the qualified-name index (fork `resolveJvmImport`,
//! `import-resolver.ts:2649-2697`).

use super::pick_jvm_declaration::pick_jvm_declaration;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared_model::{EdgeKind, Language, NodeKind, ReferenceKind};

/// JVM imports name a declaration by its fully qualified name (`import com.example.foo.Bar`), decoupled from the file
/// name, so a path lookup misses a Kotlin `Utils.kt` declaring `Bar`. The extractor's package wrappers give each
/// declaration the qualified name `com.example.foo::Bar`, which this looks up (0.95). Several declarations under one
/// name (Kotlin Multiplatform `expect` and `actual`s) go to `pick_jvm_declaration`. `None` for any other reference,
/// a name with no package, and a wildcard, which the name matcher handles.
pub fn resolve_jvm_import(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
    if r.reference_kind != ReferenceKind::Edge(EdgeKind::Imports) {
        return None;
    }
    if r.language != Language::Java && r.language != Language::Kotlin {
        return None;
    }
    let (pkg, sym) = r.reference_name.rsplit_once('.').filter(|(pkg, _)| !pkg.is_empty())?;
    if sym == "*" {
        return None;
    }
    let candidates = ctx.get_nodes_by_qualified_name(&format!("{pkg}::{sym}"));
    let best = match candidates.as_slice() {
        [] => return resolve_kotlin_facade(r, pkg, sym, ctx),
        [only] => only,
        several => pick_jvm_declaration(several, r),
    };
    Some(ResolvedRef::new(r, &best.id, 0.95, ResolvedBy::Import))
}

/// `import p.UtilsKt;` in Java names the class Kotlin compiles `p`'s `Utils.kt` top-level functions into: that file,
/// when it declares package `p` (0.9, `import-resolver.ts:2674-2681`). Kotlin code calls those functions directly, so
/// the rule is Java's only.
fn resolve_kotlin_facade(r: &UnresolvedRef, pkg: &str, sym: &str, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
    if r.language != Language::Java {
        return None;
    }
    let stem = sym
        .strip_suffix("Kt")
        .filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))?;
    let file = ctx.get_nodes_by_name(&format!("{stem}.kt")).into_iter().find(|n| {
        n.kind == NodeKind::File
            && ctx
                .get_nodes_in_file(&n.file_path)
                .iter()
                .any(|d| d.kind == NodeKind::Namespace && d.qualified_name == pkg)
    })?;
    Some(ResolvedRef::new(r, &file.id, 0.9, ResolvedBy::Import))
}
