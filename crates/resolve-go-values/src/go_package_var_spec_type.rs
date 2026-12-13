//! `go_package_var_spec_type`: the type one package-level declaration of a Go value gives it.

use std::sync::LazyLock;

use regex::Regex;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

use resolve_go_scope::{blank_go_code, go_statement_end};
use resolve_go_syntax::go_split_top_level;
use resolve_go_memo::GoMemo;
use crate::go_expr_type::go_expr_type;
use resolve_go_specs::{GoTyped, go_node_lines, go_type_text_at};
use crate::go_package_value_type_of::go_package_value_type_of;

/// `var name = value`, `name = value` in a group, `var a, name = x, y`: the names, then what follows their `=`; the
/// fork's `=(?!=)` is checked after the match (fork line 27495).
static SPEC: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?s)^\s*(?:(?:var|const)\s+)?([A-Za-z_][A-Za-z0-9_]*(?:\s*,\s*[A-Za-z_][A-Za-z0-9_]*)*)\s*=(.*)$").ok()
});

/// The type of the package-level declaration `v` of `name`: the type its spec writes (`go_package_value_type_of`), or
/// else the type of the value it gives `name`, read from its spec's text from its line's start to its end (fork
/// `goPackageVarSpecType`, `src/resolution/name-matcher.ts:27485-27502`).
pub(crate) fn go_package_var_spec_type(
    v: &Node,
    name: &str,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
    depth: u32,
) -> GoTyped {
    match go_package_value_type_of(v, ctx, go) {
        Some(None) => return Some(None),
        Some(Some(declared)) => return Some(Some(go_type_text_at(&declared.written, &declared.file, 0, None, ctx, go))),
        None => {}
    }
    let lines = go.packages.lines(ctx, &v.file_path)?;
    let code = blank_go_code(&go_node_lines(&lines, v).join("\n"));
    let end = go_statement_end(&code, usize::try_from(v.start_column).ok()?);
    let spec = SPEC.as_ref()?.captures(code.get(..end)?)?;
    if spec[2].starts_with('=') {
        return None;
    }
    let names: Vec<&str> = spec[1].split(',').map(str::trim).collect();
    let values = go_split_top_level(spec[2].trim_start(), ",");
    let k = names.iter().position(|n| *n == name)?;
    if values.len() != names.len() {
        return None;
    }
    go_expr_type(values[k], 0, &v.file_path, None, ctx, go, depth + 1, 0)
}
