//! `go_imported_chain_head_type`: the type of a Go chain that starts with an imported package's member.

use std::ops::ControlFlow;

use resolve_base_model::context::ResolutionContext;

use resolve_go_scope::GoScopeIndex;
use resolve_go_syntax::{GoChainLink, GoChainLinkKind};
use resolve_go_types::is_go_outside_package;
use resolve_go_packages::go_import_package_dir;
use resolve_go_memo::GoMemo;
use crate::go_called_type::go_called_type;
use crate::go_package_var_type_text::go_package_var_type_text;
use crate::go_type_args_link::go_type_args_link;
use resolve_go_specs::{GoTyped, go_type_text_at};

/// The type of `pkg.Var`, `pkg.New(…)`, `pkg.T{…}` or `pkg.T(x)`, the package-level variable, function or type of
/// the package `links`' operand imports, with type arguments written at the call or the literal (`pkg.F[T](…)`,
/// `pkg.List[int]{…}`), and the link the rest of the chain starts at, read as `go_receiver_chain_type` (whose
/// parameters these are) reads it (fork `goReceiverChainType`, `src/resolution/name-matcher.ts:27172-27186`).
/// `Break(Some(None))` for a package from outside the project; `Break(None)` for a chain that selects nothing, or a
/// package the index doesn't place.
#[allow(clippy::too_many_arguments)]
pub(crate) fn go_imported_chain_head_type(
    links: &[GoChainLink],
    at: usize,
    file: &str,
    index: Option<&GoScopeIndex>,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
    depth: u32,
    result: usize,
) -> ControlFlow<GoTyped, (GoTyped, usize)> {
    let (Some(head), Some(member)) = (links.first(), links.get(1).filter(|l| l.kind == GoChainLinkKind::Select))
    else {
        return ControlFlow::Break(None);
    };
    let dir = match go_import_package_dir(ctx, &go.packages, &head.text, file) {
        Some(Some(dir)) => dir,
        Some(None) if is_go_outside_package(&head.text, file, ctx, go) => return ControlFlow::Break(Some(None)),
        _ => return ControlFlow::Break(None),
    };
    let args = go_type_args_link(links, 2);
    let written = format!("{}.{}{args}", head.text, member.text);
    let next = if args.is_empty() { 2 } else { 3 };
    let wanted = if next + 1 == links.len() { result } else { 0 };
    let t = match links.get(next).map(|l| l.kind) {
        Some(GoChainLinkKind::Composite) => Some(Some(go_type_text_at(&written, file, at, index, ctx, go))),
        Some(GoChainLinkKind::Call) => {
            go_called_type(&member.text, &dir, &written, file, true, at, index, ctx, go, depth + 1, wanted)
        }
        _ => {
            let t = go_package_var_type_text(&member.text, &dir, file, true, ctx, go, depth + 1);
            return ControlFlow::Continue((t, 2));
        }
    };
    ControlFlow::Continue((t, next + 1))
}
