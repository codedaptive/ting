//! `python_exact_name_filter`: the Python bare-call candidate filter of exact-name matching.

use std::cell::OnceCell;

use resolve_name_memo::ExactNameMemo;
use crate::fits_bare_python_call::fits_bare_python_call;
use crate::is_bare_python_call::is_bare_python_call;
use crate::is_python_locally_bound::is_python_locally_bound;
use crate::is_python_name_imported_from_outside::is_python_name_imported_from_outside;
use crate::is_python_project_module::is_python_project_module;
use crate::python_file_bound_below::python_file_bound_below;
use crate::python_memo_from_imports::python_memo_from_imports;
use resolve_python_fixtures::is_fixture_in_reach_with;
use resolve_base_model::context::ResolutionContext;
use resolve_base_paths_import::build_python_module_index;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// For a bare Python call (`is_bare_python_call`), the candidates it can mean (`fits_bare_python_call`, fork
/// `name-matcher.ts:4661-4669`, applied at `14606`); `None` for any other reference, which gets no Python filter: a call
/// through a receiver chain (`a.b.name(`, the fork's chained branch, `4671-4683`) and `self.name(` / `cls.name(` are
/// not ported.
/// The two per-call facts, whether the name is imported from outside the project and whether the call's function or
/// module binds it, are worked out once per reference, on the first candidate that needs each; whether a candidate is
/// a fixture in reach (`is_fixture_in_reach_with`) is asked per candidate. Files are read through `memo`, which
/// lends the candidate file's lines to the decorator walk and keeps the module index, imports and bindings.
pub fn python_exact_name_filter<'a>(
    r: &'a UnresolvedRef,
    ctx: &'a dyn ResolutionContext,
    memo: &'a ExactNameMemo,
) -> Option<Box<dyn Fn(&Node) -> bool + 'a>> {
    if !is_bare_python_call(r, ctx, memo) {
        return None;
    }
    let outside = OnceCell::new();
    let bound = OnceCell::new();
    Some(Box::new(move |n: &Node| {
        fits_bare_python_call(
            n,
            &r.file_path,
            || {
                *outside.get_or_init(|| {
                    let imports = python_memo_from_imports(&r.file_path, ctx, memo);
                    is_python_name_imported_from_outside(&r.reference_name, &imports, |module| {
                        is_python_project_module(module, &r.file_path, memo, || build_python_module_index(ctx))
                    })
                })
            },
            || {
                is_fixture_in_reach_with(n, &r.file_path, ctx, &|path, walk| {
                    walk(memo.file(ctx, path).as_deref().map_or(&[][..], |f| f.lines.as_slice()))
                })
            },
            || {
                *bound.get_or_init(|| {
                    is_python_locally_bound(r, ctx, memo, |func| python_file_bound_below(r, func, ctx, memo))
                })
            },
        )
    }))
}
