//! Whether a Python module can write a global through its namespace dict.

use std::sync::LazyLock;

use ::regex::Regex;
use resolve_base_model::context::ResolutionContext;
use resolve_base_python::module_scope::{
    python_assignment, python_main_block_lines, python_member_lines, python_own_lines,
    python_statement_starts,
};

use crate::blank_python_strings::blank_python_strings;
use crate::python_statement_text::python_statement_text;

/// Fork `\bglobals\(\s*\)|\bvars\(\s*\)|\bsys\.modules\s*\[\s*__name__\s*\]` (name-matcher.ts:1361), `\b` ASCII.
static MODULE_NAMESPACE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?-u:\b)globals\(\s*\)|(?-u:\b)vars\(\s*\)|(?-u:\b)sys\.modules\s*\[\s*__name__\s*\]").ok()
});
/// The same without `vars()`, which inside a function is its locals (name-matcher.ts:1362).
static FUNCTION_NAMESPACE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?-u:\b)globals\(\s*\)|(?-u:\b)sys\.modules\s*\[\s*__name__\s*\]").ok()
});
/// Fork `\bglobals\(\s*\)\s*(?:\[\s*(['"])(\w+)\1\s*\]|\.\s*get\s*\()` (name-matcher.ts:1367): a literal-key use
/// or `.get`. Rust's regex has no backreference, so each quote form is written out with its own key group.
static LITERAL_USE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r#"(?-u:\b)globals\(\s*\)\s*(?:\[\s*(?:'([A-Za-z0-9_]+)'|"([A-Za-z0-9_]+)")\s*\]|\.\s*get\s*\()"#).ok()
});

/// Whether `file_path` can write its global `name` through the module's namespace dict (fork
/// `pythonDynamicGlobalWrite`, name-matcher.ts:1349-1376). Each statement outside a `__main__` block is read with
/// its continuation lines, string contents blanked for the count: `globals()`, `sys.modules[__name__]` and, on the
/// module's own lines, `vars()`, used as anything but a `globals()['key']` or `globals().get(` makes it `true`; so
/// does a `globals()['name']` that an assignment target holds.
pub fn python_dynamic_global_write(name: &str, file_path: &str, ctx: &dyn ResolutionContext) -> bool {
    let (Some(module), Some(function), Some(literal)) =
        (MODULE_NAMESPACE.as_ref(), FUNCTION_NAMESPACE.as_ref(), LITERAL_USE.as_ref())
    else {
        return false;
    };
    let lines = python_member_lines(file_path, ctx);
    let statements = python_statement_starts(file_path, ctx);
    let script = python_main_block_lines(file_path, ctx);
    let module_lines = python_own_lines(None, file_path, ctx);
    (0..lines.len())
        .filter(|&i| statements.get(i).copied().unwrap_or(false) && !script.contains(&i))
        .any(|i| {
            let statement = python_statement_text(&lines, &statements, i);
            let namespace = if module_lines.contains(&i) { module } else { function };
            let uses = namespace.find_iter(&blank_python_strings(&statement)).count();
            if uses == 0 {
                return false;
            }
            let targets = python_assignment(&statement).map(|a| a.targets).unwrap_or_default();
            let mut safe = 0;
            for m in literal.captures_iter(&statement) {
                let key = m.get(1).or(m.get(2)).map(|k| k.as_str());
                let written = key.is_some() && targets.iter().any(|t| t.contains(&m[0]));
                if written && key == Some(name) {
                    return true;
                }
                safe += 1;
            }
            uses > safe
        })
}
