//! Every binding of a Python module global in its own file.

use std::sync::LazyLock;

use ::regex::Regex;
use resolve_base_model::context::ResolutionContext;
use ::shared_model::NodeKind;

use super::{
    python_line_bindings, python_main_block_lines, python_member_lines, python_own_lines,
    python_statement_starts, PythonBinding,
};

/// Fork `^\s*global\b` (name-matcher.ts:1102), `\b` ASCII as in JavaScript.
static GLOBAL: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\s*global(?-u:\b)").ok());

/// Every binding of module global `name` in `file_path` (fork `pythonGlobalBindings` and
/// `scanPythonGlobalBindings`, name-matcher.ts:1092-1109): those on the module's own lines, then those on the own
/// lines of each function or method that declares it `global` (the innermost function, method or class around the
/// `global` line; a class body's declaration adds nothing), in line order within each region. Lines of a top-level
/// `if __name__ == "__main__":` block are script code and left out; the `global` declarations themselves are
/// dropped.
pub fn python_global_bindings(
    name: &str,
    file_path: &str,
    ctx: &dyn ResolutionContext,
) -> Vec<PythonBinding> {
    let lines = python_member_lines(file_path, ctx);
    let statements = python_statement_starts(file_path, ctx);
    let scopes: Vec<_> = ctx
        .get_nodes_in_file(file_path)
        .into_iter()
        .filter(|n| {
            matches!(
                n.kind,
                NodeKind::Class | NodeKind::Function | NodeKind::Method
            )
        })
        .collect();
    let mut regions = vec![python_own_lines(None, file_path, ctx)];
    for (i, line) in lines.iter().enumerate() {
        if !GLOBAL.as_ref().is_some_and(|re| re.is_match(line))
            || python_line_bindings(&lines, i, &statements, name).is_empty()
        {
            continue;
        }
        let at = i as u32 + 1;
        let mut around: Vec<_> = scopes
            .iter()
            .filter(|n| n.start_line <= at && n.end_line >= at)
            .collect();
        // The fork sorts innermost first and takes the first; a stable sort keeps the first of equal starts.
        around.sort_by(|a, b| b.start_line.cmp(&a.start_line));
        if let Some(scope) = around.first().filter(|n| n.kind != NodeKind::Class) {
            regions.push(python_own_lines(Some(scope), file_path, ctx));
        }
    }
    let script = python_main_block_lines(file_path, ctx);
    regions
        .iter()
        .flatten()
        .filter(|i| !script.contains(i))
        .flat_map(|&i| python_line_bindings(&lines, i, &statements, name))
        .filter(|b| *b != PythonBinding::Global)
        .collect()
}
