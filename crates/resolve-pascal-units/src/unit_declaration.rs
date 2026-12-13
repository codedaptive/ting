//! `unit_declaration`: a Pascal unit's top-level declaration of a name.

use resolve_base_model::context::ResolutionContext;
use shared_model::{Node, NodeKind};

use resolve_pascal_outline::{PascalMemo, is_routine, needs_arguments, pascal_named};
use crate::pascal_file_outline::pascal_file_outline;

/// What a unit declares by name at its top level (the fork's `UNIT_KINDS`, pascal-scope.ts:59-62).
fn is_unit_kind(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Function
            | NodeKind::Variable
            | NodeKind::Constant
            | NodeKind::Class
            | NodeKind::Struct
            | NodeKind::Interface
            | NodeKind::Enum
            | NodeKind::TypeAlias
            | NodeKind::EnumMember
    )
}

/// The declaration of `lower` at the top level of `file` (its enum values included), as code in `from_file` sees it
/// (the fork's `unitDeclaration`, pascal-scope.ts:792-805). Seen from another file, a top-level function indented
/// past the file's routine column is a class member the parse lost (see `pascal_file_outline`), not the unit's. Of
/// several, a declaration that is no routine first (a routine declared in the interface and defined in the
/// implementation is one name), then a routine called without arguments, then the first.
pub fn unit_declaration(
    file: &str,
    lower: &str,
    from_file: &str,
    ctx: &dyn ResolutionContext,
    memo: &PascalMemo,
) -> Option<Node> {
    let lost_member = |n: &Node| {
        from_file != file
            && n.kind == NodeKind::Function
            && n.start_column > pascal_file_outline(file, ctx, memo).routine_column
    };
    let decls: Vec<&Node> = pascal_named(lower, ctx, memo)
        .iter()
        .filter(|n| {
            n.file_path == file
                && is_unit_kind(n.kind)
                && (n.kind == NodeKind::EnumMember || !n.qualified_name.contains("::"))
                && !lost_member(n)
        })
        .collect();
    decls
        .iter()
        .find(|n| !is_routine(n))
        .or_else(|| decls.iter().find(|n| !needs_arguments(n)))
        .or(decls.first())
        .map(|n| (*n).clone())
}
