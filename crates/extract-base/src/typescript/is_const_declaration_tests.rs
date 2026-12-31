// codechi:test zit
// Fork 4fdda779 languages/typescript.ts:286-296: `const` declarations only; `let` and `var` are not.
use super::is_const_declaration::is_const_declaration;
use super::parse_tsjs::parse;

fn first_statement_is_const(grammar: &str, source: &str) -> bool {
    let tree = parse(grammar, source);
    is_const_declaration(tree.root_node().named_child(0).unwrap())
}

#[test]
fn const_let_and_var() {
    for grammar in ["typescript", "javascript"] {
        assert!(first_statement_is_const(grammar, "const a = 1;"), "{grammar}");
        assert!(!first_statement_is_const(grammar, "let a = 1;"), "{grammar}");
        assert!(!first_statement_is_const(grammar, "var a = 1;"), "{grammar}");
    }
}
