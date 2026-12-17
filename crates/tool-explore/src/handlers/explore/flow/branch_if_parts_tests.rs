// codechi:test zit
use super::branch_fixture_tests::{find, parse};
use super::*;
#[test]
fn if_parts_extract_actual_fields_instead_of_matching_comment_text() {
    let text = "if (ready) { run(); } else { stop(); }";
    let tree = parse("typescript", text);
    let (condition, body, alternative) =
        branch_if_parts(find(tree.root_node(), "if_statement"), text, "typescript").unwrap();
    assert_eq!(condition, "ready");
    assert_eq!(body.unwrap().kind(), "statement_block");
    assert!(alternative);
}
