//! `go_type_params_at`: the type parameters in scope at a place in a Go file.

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;

use regex::Regex;
use resolve_base_model::context::ResolutionContext;
use shared_model::{Node, NodeKind};

use resolve_go_scope::GoScopeIndex;
use resolve_go_syntax::{go_closing_bracket, go_split_top_level, go_type_param_list};
use resolve_go_packages::{go_package_dir, go_package_types};
use resolve_go_memo::GoMemo;
use crate::go_type_spec_of::go_type_spec_of;

/// A generic function or a method on a generic type anywhere in a file (fork line 27712; its lookbehind
/// `(?<![\w.])` is the leading `(?:^|[^\w.])`).
static ANY_GENERIC: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r"(?:^|[^A-Za-z0-9_.])func\s*(?:\(\s*(?:[A-Za-z_][A-Za-z0-9_]*\s+)?\*?\s*[A-Za-z_][A-Za-z0-9_]*\s*\[|[A-Za-z_][A-Za-z0-9_]*\s*\[)",
    )
    .ok()
});
/// `func Name[` (group 3), or `func (s *Set[` naming the receiver's type (group 1) (fork line 27734).
static HEAD: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r"^\s*func\s*(?:\(\s*(?:[A-Za-z_][A-Za-z0-9_]*\s+)?\*?\s*([A-Za-z_][A-Za-z0-9_]*)\s*(\[)|[A-Za-z_][A-Za-z0-9_]*\s*(\[))",
    )
    .ok()
});
/// One type argument naming a parameter, `T` (fork line 27746).
static IDENT: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\s*([A-Za-z_][A-Za-z0-9_]*)\s*$").ok());

/// How many lines past a function's first its head is read on (fork line 27731).
const HEAD_LINES: u32 = 40;

/// The type parameters in scope at byte `at` of `file`, which `index` reads: those its enclosing function declares
/// (`func Get[T any]()`), or a method's generic receiver's (`func (s *Set[T]) Add(v T)`), each with its constraint,
/// the receiver's taken from where its type declares them (fork `goTypeParamsAt`, `src/resolution/name-matcher.ts:
/// 27705-27754`). `None` for none, and at once for a file that declares no generic function. Kept per function node
/// id in `go`.
pub(crate) fn go_type_params_at(
    index: &GoScopeIndex,
    file: &str,
    at: usize,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> Option<Rc<HashMap<String, String>>> {
    if !declares_generic(index, file, go) {
        return None;
    }
    let line = u32::try_from(index.line_starts.partition_point(|&start| start <= at).max(1)).ok()?;
    let function = ctx.get_nodes_in_file(file).into_iter().find(|n| {
        matches!(n.kind, NodeKind::Function | NodeKind::Method) && n.start_line <= line && n.end_line >= line
    })?;
    let hit = go.func_type_params.borrow().get(&function.id).cloned();
    let params = hit.unwrap_or_else(|| {
        let read = Rc::new(read_params(index, file, &function, ctx, go).unwrap_or_default());
        go.func_type_params.borrow_mut().insert(function.id.clone(), Rc::clone(&read));
        read
    });
    (!params.is_empty()).then_some(params)
}

/// Whether `file` declares a generic function or a method on a generic type, read once per file.
fn declares_generic(index: &GoScopeIndex, file: &str, go: &GoMemo) -> bool {
    if let Some(&hit) = go.generic_files.borrow().get(file) {
        return hit;
    }
    let generic = ANY_GENERIC.as_ref().is_some_and(|re| re.is_match(&index.code));
    go.generic_files.borrow_mut().insert(file.to_string(), generic);
    generic
}

/// The type parameters `function`'s head declares, read from its first line on.
fn read_params(
    index: &GoScopeIndex,
    file: &str,
    function: &Node,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> Option<HashMap<String, String>> {
    let line_at = |line: u32| usize::try_from(line).ok().and_then(|l| index.line_starts.get(l).copied());
    let start = line_at(function.start_line.saturating_sub(1)).unwrap_or(0);
    let end = line_at(function.end_line.min(function.start_line + HEAD_LINES)).unwrap_or(index.code.len());
    let head = index.code.get(start..end.max(start))?;
    let generic = HEAD.as_ref()?.captures(head)?;
    let open = generic.get(0)?.end() - 1;
    let inner = go_closing_bracket(head, open).filter(|&c| c > open).map_or("", |c| &head[open + 1..c]);
    let Some(receiver) = generic.get(1) else { return Some(go_type_param_list(inner)) };
    let declared = go_package_types(ctx, receiver.as_str(), &go_package_dir(file))
        .iter()
        .filter_map(|n| go_type_spec_of(n, ctx, go))
        .find(|spec| !spec.params.is_empty());
    let constraints: Vec<String> = declared
        .map(|spec| spec.param_names.iter().map(|n| spec.params.get(n).cloned().unwrap_or_default()).collect())
        .unwrap_or_default();
    let ident = IDENT.as_ref()?;
    let mut params = HashMap::new();
    for (k, part) in go_split_top_level(inner, ",").into_iter().enumerate() {
        if let Some(found) = ident.captures(part) {
            params.insert(found[1].to_string(), constraints.get(k).cloned().unwrap_or_default());
        }
    }
    Some(params)
}
