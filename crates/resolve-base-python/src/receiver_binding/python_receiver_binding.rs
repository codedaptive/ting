//! How the code around a Python reference binds the receiver it reads.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use ::shared_model::Language;

use super::{python_scope_binding, python_statement_binds_at, PythonReceiverBinding};
use resolve_base_python_text::python_enclosing_functions;
use resolve_base_python_text::PYTHON_IDENTIFIER;

/// How the code around the Python reference `r` binds `name`, the receiver of a dotted reference (fork
/// `pythonReceiverBinding`, name-matcher.ts:766-777). `Module` for another language or a name that is no
/// identifier. A lambda or comprehension on `r`'s own statement binding it (`python_statement_binds_at`) gives
/// `Local`. Otherwise the functions and methods around `r`'s line decide, innermost first, as a closure reads the
/// binding of the function nearest it: the first that binds `name` (`python_scope_binding`) answers, and with none
/// it is `Module`.
///
/// The fork walks its `pythonFunctionIndex` (:783-797): the innermost function around the line, then each one around
/// the previous one's start line. Functions nest, so that walk visits the functions holding `r`'s line, innermost
/// first, which is `python_enclosing_functions`. Not ported: the fork's per-context memo of each scan
/// (`pythonNameScan`); each call reads again.
pub fn python_receiver_binding(
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> PythonReceiverBinding {
    let identifier = PYTHON_IDENTIFIER.as_ref().is_some_and(|re| re.is_match(name));
    if r.language != Language::Python || !identifier {
        return PythonReceiverBinding::Module;
    }
    if python_statement_binds_at(name, r, ctx) {
        return PythonReceiverBinding::Local;
    }
    python_enclosing_functions(r, ctx)
        .iter()
        .find_map(|scope| python_scope_binding(scope, name, ctx))
        .unwrap_or(PythonReceiverBinding::Module)
}
