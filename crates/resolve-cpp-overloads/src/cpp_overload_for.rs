//! `cpp_overload_for`: of one C++ class's overloads, the one a call's arguments fit best.

use crate::cpp_call_arguments::cpp_call_arguments;
use crate::cpp_overload_fit::cpp_overload_fit;
use crate::is_cpp_deleted_function::is_cpp_deleted_function;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// Of one class's overloads `candidates` of `name` (in preference order), the one the call `r`'s arguments fit best by
/// their count and string literals (`cpp_overload_fit`), the first of those that fit alike. A deleted overload
/// (`void reset(T*) = delete;`) is none a call that compiles reaches, so it is only taken when every one is; when the
/// call's arguments cannot be read, the first is taken. `None` only for no candidates (fork `cppOverloadFor`,
/// name-matcher.ts:19149-19162). The fork's next step among overloads that fit alike, by the types the arguments have
/// where the call reads them (`cppArgumentTypeChoice`, :19172-19195), is not ported: the first of them is taken.
pub fn cpp_overload_for(
    candidates: Vec<Node>,
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<Node> {
    if candidates.len() <= 1 {
        return candidates.into_iter().next();
    }
    let (callable, deleted): (Vec<Node>, Vec<Node>) =
        candidates.into_iter().partition(|n| !is_cpp_deleted_function(n, name, ctx));
    let overloads = if callable.is_empty() { deleted } else { callable };
    if overloads.len() == 1 {
        return overloads.into_iter().next();
    }
    let Some(args) = cpp_call_arguments(r, name, ctx) else {
        return overloads.into_iter().next();
    };
    let mut best: Option<(i32, Node)> = None;
    for n in overloads {
        let fit = cpp_overload_fit(&n, name, &args, ctx);
        if best.as_ref().is_none_or(|(top, _)| fit > *top) {
            best = Some((fit, n));
        }
    }
    best.map(|(_, n)| n)
}
