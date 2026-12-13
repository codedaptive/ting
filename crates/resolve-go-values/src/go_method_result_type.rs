//! `go_method_result_type`: the type a Go method call gives.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{EdgeKind, Language};

use resolve_go_syntax::is_go_type_literal;
use resolve_go_types::{GoTypeText, go_named_type_decls};
use resolve_go_memo::GoMemo;
use crate::go_func_field_result_type::go_func_field_result_type;
use crate::go_method_on_element::go_method_on_element;
use resolve_go_specs::{GO_VALUE_DEPTH, GoTyped, go_signature_result_type};

/// The type a Go method call `x.name(…)` gives on an `x` of type `t`: result `result` of the method Go selects
/// (`go_method_on_element`), or of the function a func-typed field holds (harbor's `w.jobServiceRedisClient()`
/// through a `jobServiceRedisClient func() (jm.RedisClient, error)` field) (fork `goMethodResultType`,
/// `src/resolution/name-matcher.ts:27272-27299`). `Some(None)` when `t` comes from outside the project or is
/// predeclared: what its method returns is no type of the project's. `None` when that can't be told: a struct or
/// interface literal, a generic type of a package from outside the project, whose method can hand back its type
/// argument, or a project type whose method the index doesn't show.
pub(crate) fn go_method_result_type(
    t: &GoTypeText,
    name: &str,
    file: &str,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
    depth: u32,
    result: usize,
) -> GoTyped {
    if depth > GO_VALUE_DEPTH {
        return None;
    }
    let method = go_method_on_element(t, &probe(name, file), ctx, go);
    if let Some(Some(found)) = &method {
        let node = ctx.get_node_by_id(&found.target_node_id)?;
        return go_signature_result_type(&node, ctx, go, result).map(Some);
    }
    let via_field = go_func_field_result_type(t, name, ctx, go, depth + 1, result);
    if via_field.is_some() || method.is_none() {
        return via_field;
    }
    let text = t.text.strip_prefix('*').unwrap_or(&t.text);
    if starts_struct_or_interface(text) || (!is_go_type_literal(text) && text.ends_with(']')) {
        return None;
    }
    match go_named_type_decls(&GoTypeText { text: text.to_string(), ..t.clone() }, ctx, go) {
        Some(Some(_)) => None,
        _ => Some(None),
    }
}

/// The call the method lookup is asked about: `name` called in `file`, from no node.
fn probe(name: &str, file: &str) -> UnresolvedRef {
    UnresolvedRef {
        from_node_id: String::new(),
        reference_name: name.to_string(),
        reference_kind: EdgeKind::Calls.into(),
        line: 1,
        column: 0,
        file_path: file.to_string(),
        language: Language::Go,
        candidates: None,
        row_id: None,
        name_tail: None,
    }
}

/// Whether `text` starts with the word `struct` or `interface` (fork `/^(?:struct|interface)\b/`).
fn starts_struct_or_interface(text: &str) -> bool {
    ["struct", "interface"].iter().any(|word| {
        text.strip_prefix(word).is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_'))
    })
}
