use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::project_fake::test_graph::symbol;

use tool_node_file::file_symbol_map;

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
