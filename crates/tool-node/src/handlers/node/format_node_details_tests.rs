// codechi:test rit
use ::shared::Node;
use ::shared::NodeKind;
use ::tool_support::handlers::test_graph::symbol;

use super::format_node_details::format_node_details;

fn dispatch() -> Node {
    Node {
        signature: Some("(command: Command) -> ExitCode".into()),
        ..symbol(
            "d",
            NodeKind::Function,
            "dispatch",
            "src/commands/mod.rs",
            31,
        )
    }
}

#[test]
fn the_code_is_fenced_and_numbered_from_the_start_line() {
    // The shape of golden node/dispatch-in-file.txt.
    assert_eq!(
        format_node_details(&dispatch(), Some("pub fn dispatch() {\n}"), None),
        "**dispatch** (function)\n\n**Location:** src/commands/mod.rs:31\n**Signature:** `(command: Command) -> ExitCode`\n\n```rust\n31\tpub fn dispatch() {\n32\t}\n```"
    );
}

#[test]
fn an_outline_replaces_the_code_and_a_short_docstring_is_shown() {
    let node = Node {
        docstring: Some("Runs a command.".into()),
        ..dispatch()
    };
    let text = format_node_details(&node, Some("ignored"), Some("**Members (0):**"));
    assert_eq!(
        text,
        "**dispatch** (function)\n\n**Location:** src/commands/mod.rs:31\n**Signature:** `(command: Command) -> ExitCode`\n\nRuns a command.\n\n**Members (0):**\n\n> Structural outline only. Read `src/commands/mod.rs` or call node on a specific member for its body."
    );
}

#[test]
fn a_long_docstring_and_no_code_leave_only_the_head() {
    let node = Node {
        docstring: Some("x".repeat(200)),
        signature: None,
        ..dispatch()
    };
    assert_eq!(
        format_node_details(&node, None, None),
        "**dispatch** (function)\n\n**Location:** src/commands/mod.rs:31"
    );
}
