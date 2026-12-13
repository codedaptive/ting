//! `decide_dart_reference`: the Dart references decided before name matching.

use resolve_dart_library::dart_directive_file;
use resolve_dart_members::match_dart_prefixed_call;
use resolve_name_memo::ExactNameMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

/// The decision on a Dart reference taken before strategy 0 (fork `name-matcher.ts:32803-32809`,
/// `import-resolver.ts:3192-3199`): a call through an import prefix (`match_dart_prefixed_call`), then a directive's
/// URI (`match_dart_directive`). None leaves the reference to name matching (not Dart, or neither applies);
/// `Some(None)` decides it has no edge; `Some(Some(_))` is the answer.
pub(crate) fn decide_dart_reference(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Option<Option<ResolvedRef>> {
    match_dart_prefixed_call(r, ctx, memo).or_else(|| match_dart_directive(r, ctx, memo))
}

/// A Dart `import`, `export` or `part` URI binds the file node of the one project file it names when that is not r's
/// own file, else nothing (fork `import-resolver.ts:3192-3199`; `index.ts:2072` keeps it from name matching). None
/// for any other reference.
fn match_dart_directive(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Option<Option<ResolvedRef>> {
    if r.language != Language::Dart || r.reference_kind != ReferenceKind::Edge(EdgeKind::Imports) {
        return None;
    }
    let file = dart_directive_file(&r.file_path, &r.reference_name, ctx, memo).filter(|f| *f != r.file_path);
    Some(file.and_then(|f| {
        let node = ctx.get_nodes_in_file(&f).into_iter().find(|n| n.kind == NodeKind::File)?;
        Some(ResolvedRef::new(r, &node.id, 0.9, ResolvedBy::Import))
    }))
}
