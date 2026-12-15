//! `spawn_applies`: SPEC rule 64's reason 2, `spawn`.

use super::last_segment::last_segment;
use super::own_nodes::own_nodes;
use ::shared_model::Language;
use ::tree_sitter::Node;

/// The last path segments of a Rust call or macro that starts concurrent work (SPEC rule 64).
const RUST_SPAWNS: [&str; 4] = ["spawn", "spawn_blocking", "spawn_local", "scope"];

/// The last path segments of a Python call that starts concurrent work (SPEC rule 64).
const PYTHON_SPAWNS: [&str; 9] = [
    "Thread",
    "Process",
    "Timer",
    "start_new_thread",
    "create_task",
    "ensure_future",
    "run_in_executor",
    "submit",
    "spawn",
];

/// Whether the function's own `body` (closures and lambdas included, nested functions not) calls a function, or
/// in Rust a macro, whose last path segment is one of SPEC rule 64's spawn names, at any depth.
pub(super) fn spawn_applies(body: Node, content: &str, language: Language) -> bool {
    let spawns: &[&str] = match language {
        Language::Rust => &RUST_SPAWNS,
        _ => &PYTHON_SPAWNS,
    };
    own_nodes(body, language, true).into_iter().any(|node| {
        let callee = match node.kind() {
            "call_expression" | "call" => node.child_by_field_name("function"),
            "macro_invocation" => node.child_by_field_name("macro"),
            _ => None,
        };
        callee
            .and_then(|callee| last_segment(callee, content))
            .is_some_and(|name| spawns.contains(&name))
    })
}
