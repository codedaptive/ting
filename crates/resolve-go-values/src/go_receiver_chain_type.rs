//! `go_receiver_chain_type`: the type of the Go expression a chain's links spell.

use std::ops::ControlFlow;

use resolve_base_model::context::ResolutionContext;

use resolve_go_scope::GoScopeIndex;
use resolve_go_syntax::{GoChainLink, GoChainLinkKind, go_is_slice_index};
use resolve_go_memo::GoMemo;
use crate::go_chain_head_type::go_chain_head_type;
use resolve_go_specs::{GO_VALUE_DEPTH, GoTyped, go_element_of, go_type_text_at};
use crate::go_field_type_of::go_field_type_of;
use crate::go_method_result_type::go_method_result_type;
use crate::go_sliced_type::go_sliced_type;

/// The type of the Go expression a receiver chain's `links` spell (`in`, `(*in)[i]`, `m.Items[k]`, `v.(T)[0]`,
/// `a.b().C()`) at byte `at` of `file`, which `index` reads (none at package level); `paren` says the first link is
/// a parenthesized expression (fork `goReceiverChainType`, `src/resolution/name-matcher.ts:27132-27218`). The chain's
/// operand is typed by `go_chain_head_type`; then each link in turn: a method call gives the method's result, a
/// selector the field's type, an index the element or the slice, an assertion `.(T)` a T. `result` is which result
/// of the chain's last link, a call returning several values, is wanted; a chain ending in anything else then has
/// none.
#[allow(clippy::too_many_arguments)]
pub fn go_receiver_chain_type(
    links: &[GoChainLink],
    paren: bool,
    at: usize,
    file: &str,
    index: Option<&GoScopeIndex>,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
    depth: u32,
    result: usize,
) -> GoTyped {
    if links.first()?.kind != GoChainLinkKind::Operand || depth > GO_VALUE_DEPTH {
        return None;
    }
    let last = links.last()?;
    // `….(T)` is a T, whatever the expression before it: prometheus's
    // `rw.converterPool.Get().(*otlptranslator.PrometheusConverter)` asserts what an outside `sync.Pool` hands back.
    if result == 0 && links.len() > 1 && last.kind == GoChainLinkKind::Assert && last.text != "type" {
        return Some(Some(go_type_text_at(&last.text, file, at, index, ctx, go)));
    }
    let (mut t, mut i) = match go_chain_head_type(links, paren, at, file, index, ctx, go, depth, result) {
        ControlFlow::Break(done) => return done,
        ControlFlow::Continue(head) => head,
    };
    if result > 0 && last.kind != GoChainLinkKind::Call {
        return None;
    }
    // The result a call link gives: the one asked for when it ends the chain.
    let result_of = |k: usize| if k == links.len() - 1 { result } else { 0 };
    while i < links.len() {
        let Some(Some(current)) = &t else { break };
        let link = &links[i];
        let calls = links.get(i + 1).is_some_and(|next| next.kind == GoChainLinkKind::Call);
        t = match link.kind {
            // `x.M(…)`: what the method returns.
            GoChainLinkKind::Select if calls => {
                i += 1;
                go_method_result_type(current, &link.text, file, ctx, go, depth + 1, result_of(i))
            }
            GoChainLinkKind::Select => go_field_type_of(current, &link.text, ctx, go, depth + 1),
            GoChainLinkKind::Index if go_is_slice_index(&link.text) => go_sliced_type(current, ctx, go, depth + 1),
            GoChainLinkKind::Index => go_element_of(t.clone(), ctx, go, depth + 1),
            // `.(T)` is a T, written where the expression is.
            GoChainLinkKind::Assert if link.text != "type" => {
                Some(Some(go_type_text_at(&link.text, file, at, index, ctx, go)))
            }
            _ => return None,
        };
        i += 1;
    }
    t
}
