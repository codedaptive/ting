//! `go_package_var_type_text`: the type of a Go package-level variable or constant.

use resolve_base_model::context::ResolutionContext;
use shared_model::{Language, NodeKind};

use resolve_go_packages::go_package_dir;
use resolve_go_memo::GoMemo;
use crate::go_package_var_spec_type::go_package_var_spec_type;
use resolve_go_memo::is_go_test_file;
use resolve_go_specs::{GO_VALUE_DEPTH, GoTyped};

/// The type of the package-level variable or constant `name` of the package in directory `dir`, as `from_file` sees
/// it: its own package's (`imported` false), where a `foo_test` package shares the directory and only a test file
/// sees a test file's, or an imported package's, whose test files no importer sees; read from each declaration
/// (`go_package_var_spec_type`) (fork `goPackageVarTypeText`, `src/resolution/name-matcher.ts:27459-27484`).
/// Declarations for other build targets must agree, a type or `Some(None)` alike; else, or for none, `None`.
pub(crate) fn go_package_var_type_text(
    name: &str,
    dir: &str,
    from_file: &str,
    imported: bool,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
    depth: u32,
) -> GoTyped {
    if depth > GO_VALUE_DEPTH {
        return None;
    }
    let clause = if imported { None } else { go.package_clause(ctx, from_file) };
    let mut found: GoTyped = None;
    for v in ctx.get_nodes_by_name(name) {
        let file = &v.file_path;
        if v.language != Language::Go
            || !matches!(v.kind, NodeKind::Variable | NodeKind::Constant)
            || go_package_dir(file) != dir
        {
            continue;
        }
        let visible = if imported {
            !is_go_test_file(file)
        } else {
            go.package_clause(ctx, file) == clause && (is_go_test_file(from_file) || !is_go_test_file(file))
        };
        if !visible {
            continue;
        }
        let t = go_package_var_spec_type(&v, name, ctx, go, depth + 1)?;
        // Files for other build targets may declare it differently.
        if found.as_ref().is_some_and(|f| f.as_ref().map(|f| &f.text) != t.as_ref().map(|t| &t.text)) {
            return None;
        }
        found = Some(t);
    }
    found
}
