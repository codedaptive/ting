//! `is_foreign_unnamed_dart_extension_member`: is a Dart method another library's unnamed extension member?

use resolve_dart_library::in_same_dart_library;
use crate::dart_extension_decl::dart_extension_owner_of;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use shared_model::{Language, Node, NodeKind};

/// Whether `method` is a Dart method of an unnamed `extension on X` (fork `isDartUnnamedExtensionMember`,
/// `name-matcher.ts:6916-6924`, found by `dart_extension_owner_of`) declared outside the library `from_file` belongs
/// to (`in_same_dart_library`): such an extension applies only in its own library, so a call elsewhere never reaches
/// it (fork `name-matcher.ts:25361-25366`).
pub fn is_foreign_unnamed_dart_extension_member(
    method: &Node,
    from_file: &str,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> bool {
    method.language == Language::Dart
        && method.kind == NodeKind::Method
        && dart_extension_owner_of(method, ctx, memo).is_some_and(|owner| !owner.named)
        && !in_same_dart_library(from_file, &method.file_path, ctx, memo)
}
