//! Only explicit, unconditional exits count; a nested conditional return is not a guard.
use tree_sitter::Node;
pub(crate) fn branch_always_exits(node: Node<'_>, source: &str, language: &str) -> bool {
    match node.kind() {
        "return_statement" | "break_statement" | "continue_statement" => true,
        "throw_statement" => language != "python" && language != "go",
        "raise_statement" => language == "python",
        "yield_statement" => language == "java",
        "goto_statement" => matches!(language, "go" | "c" | "cpp" | "objc"),
        "control_transfer_statement" => language == "swift",
        "jump_expression" => language == "kotlin",
        "statement_block" | "block" | "statements" | "compound_statement" | "control_structure_body" => node
            .named_child_count()
            .checked_sub(1)
            .and_then(|i| node.named_child(i))
            .is_some_and(|n| branch_always_exits(n, source, language)),
        "expression_statement" => {
            let Some(call) = node.named_child(0).filter(|n| n.kind() == "call_expression") else {
                return false;
            };
            let Some(function) = call.child_by_field_name("function") else {
                return false;
            };
            match language {
                "go" => matches!(
                    &source[function.byte_range()],
                    "panic" | "os.Exit" | "log.Fatal" | "log.Fatalf" | "log.Fatalln"
                ),
                "c" | "cpp" | "objc" => {
                    matches!(&source[function.byte_range()], "exit" | "_exit" | "abort" | "longjmp")
                }
                _ => false,
            }
        }
        _ => false,
    }
}
