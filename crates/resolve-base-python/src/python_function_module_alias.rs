//! The module a Python function binds a name to with a local `import a.b as name`.

use std::collections::BTreeSet;

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use ::shared_model::Language;

use resolve_base_python_scope::{
    python_binds_locally, python_line_bindings, python_member_lines, python_own_lines, python_statement_starts,
    PythonBinding,
};
use resolve_base_python_text::{is_python_word_char, python_enclosing_functions};

/// The module `name` is bound to by an `import a.b as name` written in the function around `r` (fork
/// `pythonFunctionModuleAlias`, name-matcher.ts:715-738). The file's import mappings read only module-level `import`
/// lines, so such a function-local alias has none. The functions and methods around `r`'s line are read innermost
/// first (`python_enclosing_functions`); the innermost whose own lines bind `name` at all decides which module: `Some`
/// only when every binding there is an import of one dotted module (`a.b:*`); `None` when it binds the name any other
/// way, to several modules, or to an undotted module (an optional dependency's name can match any project file's
/// basename). A parameter or other non-import binding of `name` in that function or any function enclosing it also
/// gives `None` (`python_binds_locally`, imports not counting, walks every enclosing function as the fork's
/// `pythonBindsLocally` does, :695-712).
pub fn python_function_module_alias(
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    // Fork `^\w+$`.
    let word = !name.is_empty() && name.chars().all(is_python_word_char);
    if r.language != Language::Python || !word {
        return None;
    }
    let lines = python_member_lines(&r.file_path, ctx);
    let statements = python_statement_starts(&r.file_path, ctx);
    for scope in &python_enclosing_functions(r, ctx) {
        let bindings: Vec<PythonBinding> = python_own_lines(Some(scope), &r.file_path, ctx)
            .into_iter()
            .flat_map(|i| python_line_bindings(&lines, i, &statements, name))
            .collect();
        if bindings.is_empty() {
            continue;
        }
        let modules: BTreeSet<&str> = bindings
            .iter()
            .map(|b| match b {
                PythonBinding::Import { key } => key.strip_suffix(":*").unwrap_or(""),
                _ => "",
            })
            .collect();
        let only = (modules.len() == 1).then(|| modules.first().copied()).flatten();
        return only
            .filter(|m| m.contains('.') && !python_binds_locally(name, r, ctx, false))
            .map(String::from);
    }
    None
}
