//! `go_chain_head_type`: the type of a Go chain's operand, and where the rest of the chain starts.

use std::ops::ControlFlow;
use std::sync::LazyLock;

use regex::Regex;
use resolve_base_model::context::ResolutionContext;

use resolve_go_scope::{GoScopeIndex, go_local_decl_at};
use resolve_go_syntax::{GoChainLink, GoChainLinkKind};
use resolve_go_types::{GoTypeText, go_named_type_decls};
use resolve_go_packages::go_package_dir;
use resolve_go_memo::GoMemo;
use crate::go_called_type::go_called_type;
use crate::go_declared_value_type::go_declared_value_type;
use crate::go_expr_type::go_expr_type;
use crate::go_imported_chain_head_type::go_imported_chain_head_type;
use crate::go_package_var_type_text::go_package_var_type_text;
use crate::go_type_args_link::go_type_args_link;
use resolve_go_specs::{GoTyped, go_type_text_at};

/// A parenthesized type a conversion names: `*pb.T`, `T` (fork line 27156).
static PAREN_TYPE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^\*?\s*[A-Za-z_][A-Za-z0-9_]*(?:\.[A-Za-z_][A-Za-z0-9_]*)?$").ok());

/// The type of the operand `links` start with, read as `go_receiver_chain_type` (whose parameters these are) reads
/// it, and the link the rest of the chain starts at (fork `goReceiverChainType`, `src/resolution/name-matcher.ts:
/// 27156-27203`): a conversion `(*pb.T)(r)` to the type the parentheses hold; another parenthesized expression; a
/// local, by its declaration, whose call (`run(x).M()`) is not typed; an imported package's member
/// (`go_imported_chain_head_type`); a composite literal `T{…}`; a call of `new`, `make`, `append` or a function of
/// the file's package, a conversion `T(x)`; or a package-level variable. `Break` with the chain's type when the
/// operand settles it.
#[allow(clippy::too_many_arguments)]
pub(crate) fn go_chain_head_type(
    links: &[GoChainLink],
    paren: bool,
    at: usize,
    file: &str,
    index: Option<&GoScopeIndex>,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
    depth: u32,
    result: usize,
) -> ControlFlow<GoTyped, (GoTyped, usize)> {
    let Some(head) = links.first() else { return ControlFlow::Break(None) };
    let kind = |k: usize| links.get(k).map(|l| l.kind);
    let result_of = |k: usize| if k + 1 == links.len() { result } else { 0 };
    let head_text = head.text.as_str();
    let names_type = PAREN_TYPE.as_ref().is_some_and(|re| re.is_match(head_text.trim()));
    if paren && kind(1) == Some(GoChainLinkKind::Call) && names_type {
        let t = go_type_text_at(head_text, file, at, index, ctx, go);
        let named = GoTypeText { text: t.text.strip_prefix('*').unwrap_or(&t.text).to_string(), ..t.clone() };
        return match go_named_type_decls(&named, ctx, go) {
            Some(Some(_)) => ControlFlow::Continue((Some(Some(t)), 2)),
            Some(None) => ControlFlow::Break(Some(None)),
            None => ControlFlow::Break(None),
        };
    }
    if paren {
        return ControlFlow::Continue((go_expr_type(head_text, at, file, index, ctx, go, depth + 1, 0), 1));
    }
    if let Some((decl, index)) = index.and_then(|ix| go_local_decl_at(ix, head_text, at).map(|d| (d, ix))) {
        // A func value's call (`run(x).M()`) is not typed here.
        if kind(1) == Some(GoChainLinkKind::Call) {
            return ControlFlow::Break(None);
        }
        return ControlFlow::Continue((go_declared_value_type(&decl, file, index, ctx, go, depth + 1), 1));
    }
    if go.packages.imports(ctx, file).iter().any(|i| i.local_name == head_text) {
        return go_imported_chain_head_type(links, at, file, index, ctx, go, depth, result);
    }
    let args = go_type_args_link(links, 1);
    let after_args = if args.is_empty() { 2 } else { 3 };
    let typed_by_args = |next: GoChainLinkKind| {
        kind(1) == Some(next) || (kind(1) == Some(GoChainLinkKind::Index) && kind(2) == Some(next))
    };
    if typed_by_args(GoChainLinkKind::Composite) {
        // `T{…}`, `List[int]{…}`.
        let t = go_type_text_at(&format!("{head_text}{args}"), file, at, index, ctx, go);
        return ControlFlow::Continue((Some(Some(t)), after_args));
    }
    let dir = go_package_dir(file);
    if typed_by_args(GoChainLinkKind::Call) {
        // `new(T)`, `make(T, …)`, `append(xs, …)`, a function of the package, one given its type arguments
        // (`F[T](…)`), a conversion `T(x)`.
        let t = if args.is_empty() && matches!(head_text, "new" | "make" | "append") {
            go_expr_type(&format!("{head_text}({})", links[1].text), at, file, index, ctx, go, depth + 1, 0)
        } else {
            let written = format!("{head_text}{args}");
            let wanted = result_of(after_args - 1);
            go_called_type(head_text, &dir, &written, file, false, at, index, ctx, go, depth + 1, wanted)
        };
        return ControlFlow::Continue((t, after_args));
    }
    ControlFlow::Continue((go_package_var_type_text(head_text, &dir, file, false, ctx, go, depth + 1), 1))
}
