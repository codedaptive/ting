//! `go_called_type`: the type a Go call of a package-level function or a conversion gives.

use resolve_base_model::context::ResolutionContext;
use shared_model::{Language, Node, NodeKind};

use resolve_go_scope::GoScopeIndex;
use resolve_go_types::GoTypeText;
use resolve_go_packages::{go_package_dir, go_package_types};
use resolve_go_memo::GoMemo;
use resolve_go_specs::{GO_VALUE_DEPTH, GoTyped, go_signature_result_type, go_type_text_at};
use resolve_go_memo::is_go_test_file;

/// The type a Go call `name(…)` gives, `name` read in the package in `dir` and `written` as the call spells it
/// (`pkg.F[T]`), the call at byte `at` of `from_file`: result `result` of its function, or the type itself for a
/// conversion `T(x)` (fork `goCalledType`, `src/resolution/name-matcher.ts:27231-27269`). An imported package's test
/// files are not seen; in the file's own package, only the declarations its `package` clause shares, and test files
/// only from a test file. A bare call the package doesn't declare may be one of a package the file dot-imports. The
/// package's declarations of the function must agree (build tags). `None` for one the index doesn't hold, or whose
/// result can't be read.
#[allow(clippy::too_many_arguments)]
pub(crate) fn go_called_type(
    name: &str,
    dir: &str,
    written: &str,
    from_file: &str,
    imported: bool,
    at: usize,
    index: Option<&GoScopeIndex>,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
    depth: u32,
    result: usize,
) -> GoTyped {
    if depth > GO_VALUE_DEPTH {
        return None;
    }
    let functions = package_functions(name, dir, from_file, imported, ctx, go);
    // kubernetes' `package watch_test` calls `NewStreamWatcher(…)` through `. "k8s.io/apimachinery/pkg/watch"`, the
    // package of its own directory.
    if functions.is_empty() && !imported && go_package_types(ctx, name, dir).is_empty() {
        let dots = go.packages.dot_imports(ctx, from_file);
        for d in &dots.dirs {
            let t = go_called_type(name, d, written, from_file, true, at, index, ctx, go, depth + 1, result);
            if t.is_some() {
                return t;
            }
        }
    }
    if functions.is_empty() {
        // `T(x)`: a conversion, when the package declares the type.
        let conversion = result == 0 && !go_package_types(ctx, name, dir).is_empty();
        return conversion.then(|| Some(go_type_text_at(written, from_file, at, index, ctx, go)));
    }
    let mut found: Option<GoTypeText> = None;
    for function in &functions {
        let t = go_signature_result_type(function, ctx, go, result)?;
        if found.as_ref().is_some_and(|f| f.text != t.text) {
            return None;
        }
        found = Some(t);
    }
    Some(found)
}

/// The Go functions named `name` in the package in `dir` that `from_file` sees.
fn package_functions(
    name: &str,
    dir: &str,
    from_file: &str,
    imported: bool,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> Vec<Node> {
    let clause = if imported { None } else { go.package_clause(ctx, from_file) };
    ctx.get_nodes_by_name(name)
        .into_iter()
        .filter(|n| {
            let file = &n.file_path;
            n.language == Language::Go
                && n.kind == NodeKind::Function
                && go_package_dir(file) == dir
                && if imported {
                    !is_go_test_file(file)
                } else {
                    go.package_clause(ctx, file) == clause && (is_go_test_file(from_file) || !is_go_test_file(file))
                }
        })
        .collect()
}
