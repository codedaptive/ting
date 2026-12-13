//! `csharp_type_arity_fits`: whether a C# type can be what a reference names, by type arguments.

use crate::csharp_declared_arity::csharp_declared_arity;
use crate::csharp_written_arity::csharp_written_arity;
use crate::is_csharp_member_kind::is_csharp_type_kind;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;
use shared_model::ReferenceKind;

/// Fork `csharpTypeArityFits` (`name-matcher.ts:8249-8254`): a `references` or `instantiates` name written with type
/// arguments means a type (of `is_csharp_type_kind`, or a Razor component) declaring as many:
/// `new List<CatalogBrand>()` is not a non-generic page `List`. Any other reference or candidate, and a name written without them or with a list
/// that does not close on its line, fits.
pub fn csharp_type_arity_fits(
    ty: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> bool {
    let named = matches!(
        r.reference_kind,
        ReferenceKind::Edge(EdgeKind::References | EdgeKind::Instantiates)
    );
    let typed = is_csharp_type_kind(ty.kind) || (ty.kind == NodeKind::Component && ty.language == Language::Razor);
    if !named || !typed {
        return true;
    }
    match csharp_written_arity(r, ctx, memo) {
        None | Some(0) => true,
        Some(written) => written == csharp_declared_arity(ty, ctx, memo),
    }
}
