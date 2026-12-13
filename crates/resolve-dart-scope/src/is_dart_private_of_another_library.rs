//! `is_dart_private_of_another_library`: is a node a `_name` another Dart library declares?

use resolve_dart_library::dart_private_visible;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::Node;
use shared_model::Visibility;

/// Whether `n` is a private Dart declaration in another file that is no file of the reference's library
/// (`dart_private_visible`), which nothing written in that library can mean (fork `isDartPrivateOfAnotherLibrary`,
/// `name-matcher.ts:5224-5227`). It leaves the candidates before one is picked, so the library's own declaration wins
/// where another library's namesake would have ranked first.
pub(crate) fn is_dart_private_of_another_library(
    n: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> bool {
    n.language == Language::Dart
        && n.visibility == Some(Visibility::Private)
        && n.file_path != r.file_path
        && !dart_private_visible(&r.file_path, &n.file_path, ctx, memo)
}
