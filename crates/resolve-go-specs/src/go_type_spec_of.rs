//! `go_type_spec_of`: a Go type declaration read from its source.

use std::rc::Rc;
use std::sync::LazyLock;

use regex::Regex;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

use resolve_go_scope::{blank_go_code, go_statement_end};
use resolve_go_syntax::{go_closing_bracket, go_split_top_level, go_type_param_list};
use resolve_go_memo::GoMemo;
use crate::go_node_lines::go_node_lines;
use resolve_go_memo::GoTypeSpec;

/// The type's name, where its node starts (fork line 27645).
static NAME: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^[A-Za-z_][A-Za-z0-9_]*").ok());
/// A type parameter list, `T any` or `K, V comparable`, not a slice's or an array's `[]` or `[4]` (fork line 27656).
static PARAMS: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^\s*[A-Za-z_][A-Za-z0-9_]*(?:\s*,\s*[A-Za-z_][A-Za-z0-9_]*)*\s+[^\s,\]]").ok()
});

/// The Go type declaration `node` is, read from its source where the node starts (at the type's name): whether it is
/// an alias, its type parameters, and the type after them (fork `goTypeSpec`, `src/resolution/name-matcher.ts:
/// 27633-27669`). `None` when no type follows the name. Kept per node id in `go`.
pub fn go_type_spec_of(node: &Node, ctx: &dyn ResolutionContext, go: &GoMemo) -> Option<Rc<GoTypeSpec>> {
    if let Some(hit) = go.type_specs.borrow().get(&node.id) {
        return hit.clone();
    }
    let spec = read_spec(node, ctx, go).map(Rc::new);
    go.type_specs.borrow_mut().insert(node.id.clone(), spec.clone());
    spec
}

/// `go_type_spec_of`'s answer, read from the declaration's lines.
fn read_spec(node: &Node, ctx: &dyn ResolutionContext, go: &GoMemo) -> Option<GoTypeSpec> {
    let lines = go.packages.lines(ctx, &node.file_path).unwrap_or_default();
    let code = blank_go_code(&go_node_lines(&lines, node).join("\n"));
    let column = usize::try_from(node.start_column).ok()?;
    let name = NAME.as_ref()?.find(code.get(column..)?)?;
    let mut i = column + name.end();
    let skip = |i: usize| i + code[i..].bytes().take_while(|&c| c == b' ' || c == b'\t').count();
    i = skip(i);
    let mut spec = GoTypeSpec::default();
    if code.as_bytes().get(i) == Some(&b'[') {
        let close = go_closing_bracket(&code, i).filter(|&c| c > i);
        let inner = close.map_or("", |c| &code[i + 1..c]);
        if let (Some(close), true) = (close, PARAMS.as_ref().is_some_and(|re| re.is_match(inner))) {
            spec.params = Rc::new(go_type_param_list(inner));
            spec.param_names = go_split_top_level(inner, ",").iter().filter_map(|p| param_name(p)).collect();
            i = skip(close + 1);
        }
    }
    spec.alias = code.as_bytes().get(i) == Some(&b'=');
    if spec.alias {
        i += 1;
    }
    spec.underlying = code[i..go_statement_end(&code, i)].trim().to_string();
    (!spec.underlying.is_empty()).then_some(spec)
}

/// The name a part of a type parameter list starts with: `K` of `K comparable`.
fn param_name(part: &str) -> Option<String> {
    NAME.as_ref()?.find(part.trim_start()).map(|m| m.as_str().to_string())
}
