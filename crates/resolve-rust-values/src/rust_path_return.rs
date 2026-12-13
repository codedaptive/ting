//! `rust_path_return`: read call signatures; the written owner for outside constructors and an unread new/default.

use crate::rust_signature_type::rust_signature_type;
use crate::rust_value_effects::rust_unwrapped;
use resolve_rust_calls::rust_owned_methods;
use resolve_rust_lookup::rust_use_path;
use resolve_rust_lookup::rust_walked_items;
use resolve_rust_types::rust_path_head;
use resolve_rust_types::rust_read_type;
use resolve_rust_type_lookup::rust_type_lookup;
use resolve_rust_types::RustTypeKind;
use resolve_rust_types::RustWrittenType;
use resolve_rust_context::RustCx;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{Language, Node, NodeKind};

pub(crate) fn rust_path_return(
    callee: &str,
    at: usize,
    unwraps: usize,
    r: &UnresolvedRef,
    cx: RustCx,
) -> Option<RustWrittenType> {
    let (path, method, _) = rust_path_head(callee)?;
    let owner = path
        .last()
        .is_some_and(|p| p.starts_with(char::is_uppercase));
    let written = RustWrittenType {
        text: path.join("::"),
        file: r.file_path.clone(),
        at,
        ..Default::default()
    };
    let functions = if owner {
        match owned_functions(&written, &method, unwraps, r, cx) {
            Ok(methods) => methods,
            Err(early) => return early,
        }
    } else {
        free_functions(&path, &method, at, r, cx)?
    };
    let value = rust_unwrapped(shared_signature(&functions, cx)?, unwraps)?;
    if !owner {
        return Some(value);
    }
    if value.text.trim() == "Self"
        || rust_path_head(&value.text).is_some_and(|(_, n, _)| path.last() == Some(&n))
    {
        return Some(written);
    }
    // Any other text means what it does where it is written, which methods in several files
    // may read differently (fork name-matcher.ts:12594-12597, 4fdda779).
    functions
        .windows(2)
        .all(|w| w[0].file_path == w[1].file_path)
        .then_some(value)
}

/// The type's functions named `method`, or `Err` with the answer when the index holds none to read.
fn owned_functions(
    written: &RustWrittenType,
    method: &str,
    unwraps: usize,
    r: &UnresolvedRef,
    cx: RustCx,
) -> Result<Vec<Node>, Option<RustWrittenType>> {
    // An outside type's function the index can't read: one that constructs makes the type
    // (`File::open(p)?`); another may hand out anything (fork name-matcher.ts:12573-12580, 4fdda779).
    let outside = || Err(constructs(method).then(|| written.clone()));
    let read = rust_read_type(written, r, cx);
    let (name, path) = match read.kind {
        RustTypeKind::Named { name, path, .. } => (name, path),
        _ => return Err(None),
    };
    let lookup = rust_type_lookup(&name, &path, &read.written.file, read.written.at, r, cx);
    if lookup.1 {
        return outside();
    }
    let methods = rust_owned_methods(&lookup.3, method, &lookup.0, r, cx);
    if methods.is_empty() {
        // A function the index doesn't hold (a derived `Default`) makes the type only as `new` or `default`.
        return Err((matches!(method, "new" | "default") && unwraps == 0).then(|| written.clone()));
    }
    Ok(methods)
}

/// Whether `method` reads as a constructor: the fork's
/// `^(?:new|default|from|open|create|connect|bind|empty|(?:new|with|from)_\w+)$` (name-matcher.ts:12576, 4fdda779).
fn constructs(method: &str) -> bool {
    if matches!(
        method,
        "new" | "default" | "from" | "open" | "create" | "connect" | "bind" | "empty"
    ) {
        return true;
    }
    ["new_", "with_", "from_"].iter().any(|p| {
        method.strip_prefix(p).is_some_and(|rest| {
            !rest.is_empty() && rest.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        })
    })
}

/// The return type every candidate's signature writes; `None` when there is none or they differ.
fn shared_signature(functions: &[Node], cx: RustCx) -> Option<RustWrittenType> {
    let made = rust_signature_type(functions.first()?, cx)?;
    functions
        .iter()
        .all(|f| rust_signature_type(f, cx).is_some_and(|v| v.text == made.text))
        .then_some(made)
}

fn free_functions(
    path: &[String],
    method: &str,
    at: usize,
    r: &UnresolvedRef,
    cx: RustCx,
) -> Option<Vec<shared_model::Node>> {
    let all: Vec<_> = cx
        .ctx
        .get_nodes_by_name(method)
        .into_iter()
        .filter(|n| n.language == Language::Rust && n.kind == NodeKind::Function)
        .collect();
    let same: Vec<_> = all
        .iter()
        .filter(|n| n.file_path == r.file_path)
        .cloned()
        .collect();
    if path.is_empty() && !same.is_empty() {
        return Some(same);
    }
    let mut full = if let Some(first) = path.first() {
        rust_use_path(first, &r.file_path, Some(at), cx).unwrap_or_else(|| vec![first.clone()])
    } else {
        rust_use_path(method, &r.file_path, Some(at), cx)?
    };
    if !path.is_empty() {
        full.extend_from_slice(&path[1..]);
        full.push(method.to_string());
    }
    let walked = rust_walked_items(&full, &r.file_path, at, cx)?;
    Some(
        all.into_iter()
            .filter(|n| walked.iter().any(|w| w.id == n.id))
            .collect(),
    )
}
