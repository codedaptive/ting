//! `is_cfml_method_in_scope`: whether a bare CFML call can mean a given method.

use resolve_name_memo::ExactNameMemo;
use crate::cfml_chain::cfml_chain;
use resolve_name_memo::has_no_receiver_on_line;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;
use std::cell::OnceCell;
use std::collections::HashSet;

/// The judge of whether bare CFML call `r` can mean a method candidate (fork `isCfmlMethodInScope`,
/// `name-matcher.ts:8772-8776`): any method when `r` is not written in a `.cfc` file (a `.cfm` template runs inside
/// whatever scope renders it) or has a receiver on its line (`has_no_receiver_on_line`; a chained `.then()` arrives
/// bare); else only a method in `r`'s component file or a component it extends (`cfml_chain`). The receiver and the
/// chain are read once per judge, on the first candidate it is asked about, as the fork memoizes both per context;
/// files are read through `memo`, once per resolver.
pub(crate) fn is_cfml_method_in_scope<'a>(
    r: &'a UnresolvedRef,
    ctx: &'a dyn ResolutionContext,
    memo: &'a ExactNameMemo,
) -> impl Fn(&Node) -> bool + 'a {
    let chain: OnceCell<Option<HashSet<String>>> = OnceCell::new();
    move |method: &Node| {
        chain
            .get_or_init(|| {
                (r.file_path.to_lowercase().ends_with(".cfc") && has_no_receiver_on_line(r, ctx, memo))
                    .then(|| cfml_chain(&r.file_path, ctx, memo))
            })
            .as_ref()
            .is_none_or(|files| files.contains(&method.file_path))
    }
}
