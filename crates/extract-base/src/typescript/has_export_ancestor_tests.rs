// codechi:test zit
// Fork 4fdda779 languages/typescript.ts:266-275: any export_statement ancestor, however deep.
use super::has_export_ancestor::has_export_ancestor;
use super::parse_tsjs::{first_of_kind, parse};

#[test]
fn nested_arrow_under_export_is_exported() {
    for grammar in ["typescript", "javascript"] {
        let tree = parse(grammar, "export const X = () => { return 1; };");
        assert!(has_export_ancestor(first_of_kind(tree.root_node(), "arrow_function")), "{grammar}");
    }
}

#[test]
fn unexported_declaration_is_not() {
    let tree = parse("typescript", "const X = () => 1;");
    assert!(!has_export_ancestor(first_of_kind(tree.root_node(), "arrow_function")));
}
