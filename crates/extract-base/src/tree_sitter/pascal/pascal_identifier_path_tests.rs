// codechi:test zit
use super::pascal_probe_tests_support::{find, with_pascal};

fn path(expression: &str) -> Option<Vec<String>> {
    let source = format!("program P;\nbegin\n  X := {expression};\nend.");
    with_pascal(&source, |ctx, root| ctx.pascal_identifier_path(find(root, "exprDot", 0)))
}

// tree-sitter.ts:10127-10138: a plain dotted name's identifiers, head first; `None` through a call or an index.
#[test]
fn identifiers_of_a_plain_dotted_name_only() {
    assert_eq!(path("Self.A.B"), Some(vec!["Self".into(), "A".into(), "B".into()]));
    assert_eq!(path("FProvider.Value"), Some(vec!["FProvider".into(), "Value".into()]));
    assert_eq!(path("A(1).B"), None);
    assert_eq!(path("Items[0].B"), None);
}
