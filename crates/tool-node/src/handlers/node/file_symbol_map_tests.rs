// codechi:test rit
use ::shared::Node;
use ::shared::NodeKind;
use ::tool_support::handlers::test_graph::symbol;

use super::file_symbol_map::file_symbol_map;

#[test]
fn each_symbol_is_its_name_kind_signature_and_line() {
    // The shape of golden node/commands-mod-symbols.txt.
    let node = Node {
        signature: Some("(command:\n    Command) -> ExitCode".into()),
        ..symbol("d", NodeKind::Function, "dispatch", "src/mod.rs", 31)
    };
    let plain = symbol("r", NodeKind::Function, "run", "src/mod.rs", 90);
    assert_eq!(
        file_symbol_map("**Symbols**", &[node, plain]),
        [
            "**Symbols**",
            "- `dispatch` (function) (command: Command) -> ExitCode — :31",
            "- `run` (function) — :90"
        ]
    );
}
