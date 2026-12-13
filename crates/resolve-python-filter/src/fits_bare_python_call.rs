//! `fits_bare_python_call`: whether a bare Python call can mean a candidate.

use shared_model::Node;
use shared_model::NodeKind;

/// Whether a bare Python call written in `ref_file` (`is_bare_python_call`) can mean `n` (the bare branch of fork
/// `fitsPythonCallShape`, `name-matcher.ts:4661-4669`), in this order:
/// - a method never (`4663`): Python has no implicit `self`;
/// - a node of `ref_file` always (`4664`);
/// - nothing else when `outside`, the call's file taking the name `from` a module outside the project (`4666`,
///   `is_python_name_imported_from_outside`): `render()` after `from django.shortcuts import render`;
/// - else `n` when `in_reach`, a pytest fixture in reach of `ref_file` (`is_fixture_in_reach`), which a test takes as a
///   parameter of its name, or when not `bound`, the call's function or module not binding the name above the call
///   (`4669`, `is_python_locally_bound`): `view(request)` after `view = UserView.as_view()` is the local.
///
/// The three facts are asked lazily, in the fork's order, and only as far as the decision needs them; the caller
/// (`python_exact_name_filter`) works each out.
pub(crate) fn fits_bare_python_call(
    n: &Node,
    ref_file: &str,
    outside: impl FnOnce() -> bool,
    in_reach: impl FnOnce() -> bool,
    bound: impl FnOnce() -> bool,
) -> bool {
    if n.kind == NodeKind::Method {
        return false;
    }
    if n.file_path == ref_file {
        return true;
    }
    if outside() {
        return false;
    }
    in_reach() || !bound()
}
