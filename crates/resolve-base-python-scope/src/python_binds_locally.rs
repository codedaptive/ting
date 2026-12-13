//! Whether a Python name is bound by the function around a reference.

use std::sync::LazyLock;

use ::regex::Regex;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

use super::{
    python_line_bindings, python_member_lines, python_own_lines, python_statement_starts,
    PythonBinding,
};
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_python_text::python_enclosing_functions;

/// Fork `^\s*(?:async\s+)?def\b` (name-matcher.ts:706), `\b` ASCII as in JavaScript.
static DEF: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^\s*(?:async\s+)?def(?-u:\b)").ok());

/// Whether `name`, read at `r`, is bound by the calling function or one that encloses it rather than being the
/// module global (fork `pythonBindsLocally`, name-matcher.ts:695-712). The functions and methods around the ref's
/// line are read innermost first (`python_enclosing_functions`), each over its own lines (`python_own_lines`): a `global name` there means the
/// global, `false`; a parameter of that name in its header (the node's signature, then the `def` line and its
/// continuation lines) or any other binding means `true`. With `imports_bind` false an import of the name is no
/// shadow: it binds the same module the file imports. No function binding it means `false`.
pub fn python_binds_locally(
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports_bind: bool,
) -> bool {
    let lines = python_member_lines(&r.file_path, ctx);
    let statements = python_statement_starts(&r.file_path, ctx);
    let Some(param) = cached_regex(&format!(
        r"[(,]\s*\*{{0,2}}{}\s*[:=,)]",
        ::regex::escape(name)
    )) else {
        return false;
    };
    for scope in &python_enclosing_functions(r, ctx) {
        let own = python_own_lines(Some(scope), &r.file_path, ctx);
        let bindings: Vec<PythonBinding> = own
            .iter()
            .flat_map(|&i| python_line_bindings(&lines, i, &statements, name))
            .collect();
        if bindings.contains(&PythonBinding::Global) {
            return false;
        }
        let def = own
            .iter()
            .copied()
            .find(|&i| DEF.as_ref().is_some_and(|re| re.is_match(&lines[i])));
        let mut header = scope.signature.clone().unwrap_or_default();
        let from = def.unwrap_or(lines.len());
        for j in (from..lines.len())
            .take_while(|&j| j == from || !statements.get(j).copied().unwrap_or(false))
        {
            header.push_str(&lines[j]);
        }
        if param.is_match(&header) {
            return true;
        }
        if bindings
            .iter()
            .any(|b| !matches!(b, PythonBinding::Import { .. }) || imports_bind)
        {
            return true;
        }
    }
    false
}
